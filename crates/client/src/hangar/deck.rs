//! The hangar deck as a `sim` tile map: tiles outside the deck outline
//! are walls, so a ship flies with the game's own physics and bounces off
//! the hangar's walls and its blue barrier.

use sim::map::TileMap;

/// Whether point `p` is inside polygon `poly` (even-odd rule).
pub fn inside(poly: &[(i32, i32)], p: (i32, i32)) -> bool {
    let (px, py) = (p.0 as i64, p.1 as i64);
    let mut odd = false;
    let n = poly.len();
    for i in 0..n {
        let (ax, ay) = (poly[i].0 as i64, poly[i].1 as i64);
        let (bx, by) = (poly[(i + 1) % n].0 as i64, poly[(i + 1) % n].1 as i64);
        if (ay > py) != (by > py) {
            // x where the edge crosses the row, compared without division.
            let lhs = (px - ax) * (by - ay);
            let rhs = (bx - ax) * (py - ay);
            if (by > ay && lhs < rhs) || (by < ay && lhs > rhs) {
                odd = !odd;
            }
        }
    }
    odd
}

/// The deck as tiles (16 picture pixels each): open where the tile's
/// middle is inside the deck outline, walls everywhere else in and around
/// the picture.
pub fn tile_map(deck: &[(i32, i32)]) -> TileMap {
    let mut m = TileMap::empty();
    let max_x = deck.iter().map(|p| p.0).max().unwrap_or(0) / 16 + 4;
    let max_y = deck.iter().map(|p| p.1).max().unwrap_or(0) / 16 + 4;
    for ty in 0..=max_y.min(1023) {
        for tx in 0..=max_x.min(1023) {
            if !inside(deck, (tx * 16 + 8, ty * 16 + 8)) {
                m.set(tx as i64, ty as i64, 1);
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deck() -> Vec<(i32, i32)> {
        crate::hangar::layout::parse(include_str!("../../../../assets/hangar/layout.txt"))
            .unwrap()
            .deck
    }

    #[test]
    fn inside_test() {
        let square = [(0, 0), (100, 0), (100, 100), (0, 100)];
        assert!(inside(&square, (50, 50)));
        assert!(!inside(&square, (150, 50)));
        assert!(!inside(&square, (50, -5)));
    }

    #[test]
    fn deck_open_walls_and_barrier_solid() {
        let m = tile_map(&deck());
        let solid = |px: i64, py: i64| m.is_solid(px / 16, py / 16);
        assert!(!solid(930, 700), "the middle of the deck is open");
        assert!(!solid(1420, 670), "the right door alcove is open");
        assert!(solid(930, 380), "the blue barrier is a wall");
        assert!(solid(930, 200), "space beyond the barrier is shut");
        assert!(solid(480, 700), "the left wall");
        assert!(solid(1380, 500), "the right wall above the alcove");
        assert!(solid(930, 1040), "the bottom wall");
        assert!(solid(530, 1000), "the cut-off bottom-left corner");
    }

    #[test]
    fn every_spot_is_on_open_deck() {
        let l = crate::hangar::layout::parse(include_str!("../../../../assets/hangar/layout.txt"))
            .unwrap();
        let m = tile_map(&l.deck);
        for s in &l.spots {
            assert!(!m.is_solid(s.x as i64 / 16, s.y as i64 / 16), "spot {s:?}");
        }
    }
}
