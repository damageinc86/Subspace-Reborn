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
/// A clicked ship rolling onto the pad (and the old one back), and a
/// landed ship turning round to face the bay again.
pub const SWAP_TICKS: u32 = 90;
pub const SPIN_TICKS: u32 = 40;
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

/// How the picture fills a window: (scale, left, top). The largest whole
/// scale that fits (at least 1), centred, black bars around.
pub fn fit(window: (f32, f32)) -> (f32, f32, f32) {
    let s = ((window.0 / PICTURE_W).floor())
        .min((window.1 / PICTURE_H).floor())
        .max(1.0);
    (
        s,
        ((window.0 - PICTURE_W * s) / 2.0).floor(),
        ((window.1 - PICTURE_H * s) / 2.0).floor(),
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

/// The parking spot (index into `l.spots`) whose ship covers `p`: seen
/// from above, a square 36 x scale centred on the spot.
pub fn spot_at(l: &Layout, p: (i32, i32)) -> Option<usize> {
    l.spots.iter().position(|s| {
        let half = 18 * s.scale as i32;
        (p.0 - s.x).abs() < half && (p.1 - s.y).abs() < half
    })
}

/// The picked ship's outline: three slow flashes (40 ticks on, 40 off),
/// then on for good.
pub fn outline_visible(ticks_since_pick: u32) -> bool {
    ticks_since_pick >= 240 || (ticks_since_pick / 40).is_multiple_of(2)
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
    fn fit_scales() {
        assert_eq!(fit((1280.0, 720.0)), (2.0, 0.0, 0.0));
        assert_eq!(fit((1920.0, 1080.0)), (3.0, 0.0, 0.0));
        assert_eq!(fit((1366.0, 768.0)), (2.0, 43.0, 24.0));
        assert_eq!(fit((500.0, 300.0)), (1.0, -70.0, -30.0));
    }

    #[test]
    fn mouse_maps_back() {
        assert_eq!(to_picture((683.0, 384.0), fit((1366.0, 768.0))), (320, 180));
    }

    #[test]
    fn hits() {
        let l = layout();
        assert_eq!(station_at(&l, (15, 25)), Some(0));
        assert_eq!(station_at(&l, (45, 25)), None);
        // Seen from above: the ship is a 36 x scale square on its spot.
        assert_eq!(spot_at(&l, (100, 200)), Some(0));
        assert_eq!(spot_at(&l, (135, 235)), Some(0));
        assert_eq!(spot_at(&l, (100, 165)), Some(0));
        assert_eq!(spot_at(&l, (140, 200)), None);
        assert_eq!(spot_at(&l, (100, 160)), None);
    }

    #[test]
    fn outline_flashes() {
        assert!(outline_visible(0));
        assert!(!outline_visible(40));
        assert!(outline_visible(80));
        assert!(!outline_visible(200));
        assert!(outline_visible(240));
        assert!(outline_visible(1000));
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
