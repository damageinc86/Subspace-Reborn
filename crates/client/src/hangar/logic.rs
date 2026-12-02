//! The hangar's rules, kept apart from drawing so they can be tested:
//! fitting the picture to the window, what the mouse is over, and the
//! picked ship's fading outline.

use super::layout::Layout;

/// How long the picked ship's green outline takes to fade (updates, 1/100 s).
pub const OUTLINE_TICKS: u32 = 300;
/// A ship's picture is 36 pixels across (picture pixels = game pixels).
pub const SHIP_PX: f32 = 36.0;

/// How a picture of `size` fills a window: (scale, left, top). It keeps its
/// shape, centred (owner, 2026-11-29).
pub fn fit(window: (f32, f32), size: (i32, i32)) -> (f32, f32, f32) {
    let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let s = (window.0 / w).min(window.1 / h).max(0.01);
    (
        s,
        ((window.0 - w * s) / 2.0).max(0.0).floor(),
        ((window.1 - h * s) / 2.0).max(0.0).floor(),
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

/// The parking spot (index into `l.spots`) whose ship covers `p`.
pub fn spot_at(l: &Layout, p: (i32, i32)) -> Option<usize> {
    l.spots.iter().position(|s| {
        let half = SHIP_PX / 2.0 * s.scale as f32;
        ((p.0 - s.x) as f32).abs() < half && ((p.1 - s.y) as f32).abs() < half
    })
}

/// The picked ship's outline fades away after it is picked.
pub fn outline_alpha(elapsed: u32) -> f32 {
    (1.0 - elapsed as f32 / OUTLINE_TICKS as f32).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hangar::layout::parse;

    #[test]
    fn fit_scales_and_centres() {
        assert_eq!(fit((1920.0, 1080.0), (1920, 1080)), (1.0, 0.0, 0.0));
        let (s, x, y) = fit((1280.0, 1024.0), (1920, 1080));
        assert!((s - 1280.0 / 1920.0).abs() < 1e-6);
        assert_eq!(x, 0.0);
        assert!(y > 0.0);
    }

    #[test]
    fn mouse_maps_back() {
        let f = fit((960.0, 540.0), (1920, 1080));
        assert_eq!(to_picture((480.0, 270.0), f), (960, 540));
    }

    #[test]
    fn hits() {
        let l = parse(include_str!("../../../../assets/hangar/layout.txt")).unwrap();
        assert_eq!(station_at(&l, (500, 200)), Some(0));
        assert_eq!(station_at(&l, (930, 700)), None);
        assert_eq!(spot_at(&l, (620, 560)), Some(0));
        assert_eq!(spot_at(&l, (930, 700)), None);
    }

    #[test]
    fn outline_fades() {
        assert_eq!(outline_alpha(0), 1.0);
        assert!(outline_alpha(OUTLINE_TICKS / 2) > 0.4);
        assert_eq!(outline_alpha(OUTLINE_TICKS), 0.0);
    }
}
