//! Translated from zero's `zero/RegionRegistry.cpp` / `.h` (plushmonkey,
//! MIT licence; see THIRD_PARTY_NOTICES.md): the map split into areas a
//! ship of one radius can fly between, so a path search between two areas
//! is refused at once.
//!
//! Left out: zero's `FillSolid` pass. It only fills a scratch list of
//! "potential edges" whose use is commented out in zero, and its events go
//! to Devastation's base manager; nothing the bots do depends on it.

use super::map::ZMap;
use super::math::v2;

pub type RegionIndex = u32;
pub const UNDEFINED_REGION: RegionIndex = u32::MAX;

/// `RegionRegistry`.
pub struct RegionRegistry {
    region_count: RegionIndex,
    coord_regions: Vec<RegionIndex>,
}

#[inline]
fn valid(x: u16, y: u16) -> bool {
    x < 1024 && y < 1024
}

impl RegionRegistry {
    /// `CreateAll`: flood fill every area a ship of `radius` (tiles) can
    /// reach.
    pub fn create_all(map: ZMap, radius: f32) -> Self {
        let mut r = Self {
            region_count: 0,
            coord_regions: vec![UNDEFINED_REGION; 1024 * 1024],
        };
        let mut stack: Vec<(u16, u16)> = Vec::new();
        for y in 0..1024u16 {
            for x in 0..1024u16 {
                if r.coord_regions[y as usize * 1024 + x as usize] != UNDEFINED_REGION {
                    continue;
                }
                if !map.can_overlap_tile(v2(x as f32, y as f32), radius, 0xFFFF) {
                    continue;
                }
                let index = r.region_count;
                r.region_count += 1;
                r.fill_empty(map, radius, index, (x, y), &mut stack);
            }
        }
        r
    }

    /// `RegionFiller::FillEmpty`.
    fn fill_empty(
        &mut self,
        map: ZMap,
        radius: f32,
        index: RegionIndex,
        coord: (u16, u16),
        stack: &mut Vec<(u16, u16)>,
    ) {
        // (The caller already checked `CanOverlapTile` for this tile.)
        self.coord_regions[coord.1 as usize * 1024 + coord.0 as usize] = index;
        stack.push(coord);
        while let Some((cx, cy)) = stack.pop() {
            let from = v2(cx as f32 + 0.5, cy as f32 + 0.5);
            for to in [
                (cx.wrapping_sub(1), cy),
                (cx.wrapping_add(1), cy),
                (cx, cy.wrapping_sub(1)),
                (cx, cy.wrapping_add(1)),
            ] {
                // `TraverseEmpty`.
                if !valid(to.0, to.1) {
                    continue;
                }
                let i = to.1 as usize * 1024 + to.0 as usize;
                if self.coord_regions[i] != UNDEFINED_REGION {
                    continue;
                }
                let to_pos = v2(to.0 as f32 + 0.5, to.1 as f32 + 0.5);
                if map.can_traverse(from, to_pos, radius, 0xFFFF) {
                    self.coord_regions[i] = index;
                    stack.push(to);
                }
            }
        }
    }

    pub fn region_index(&self, x: u16, y: u16) -> RegionIndex {
        if !valid(x, y) {
            return UNDEFINED_REGION;
        }
        self.coord_regions[y as usize * 1024 + x as usize]
    }

    /// `IsConnected`.
    pub fn is_connected(&self, a: (u16, u16), b: (u16, u16)) -> bool {
        if !valid(a.0, a.1) || !valid(b.0, b.1) {
            return false;
        }
        let first = self.coord_regions[a.1 as usize * 1024 + a.0 as usize];
        if first == UNDEFINED_REGION {
            return false;
        }
        first == self.coord_regions[b.1 as usize * 1024 + b.0 as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::map::TileMap;

    #[test]
    fn walls_split_regions_and_gaps_join_them_by_size() {
        // A wall across the map at x = 500 with a 2-tile gap (y 600..=601).
        let mut m = TileMap::empty();
        for y in 0..1024 {
            if y != 600 && y != 601 {
                m.set(500, y, 1);
            }
        }
        let z = ZMap::new(&m);
        let small = RegionRegistry::create_all(z, 14.0 / 16.0);
        assert!(
            small.is_connected((400, 400), (600, 400)),
            "2-tile gap fits 14 px"
        );
        let big = RegionRegistry::create_all(z, 20.0 / 16.0);
        assert!(!big.is_connected((400, 400), (600, 400)), "not 20 px");
        assert!(big.is_connected((400, 400), (400, 900)));
        assert!(!small.is_connected((500, 400), (400, 400)), "inside a wall");
    }
}
