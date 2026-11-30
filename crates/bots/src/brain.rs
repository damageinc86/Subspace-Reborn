//! One bot's brain: its tree, its memory and its dice.

use crate::path::Pathfinder;
use crate::reach::Reach;
use sim::map::TileMap;

/// Map knowledge shared by every bot in an arena: reach and a path finder
/// per ship radius, built when first needed.
#[derive(Default)]
pub struct MapCache {
    entries: Vec<(i64, Reach, Pathfinder)>,
    /// Path searches done this tick (the runner resets it each tick).
    pub searches: u32,
}

impl MapCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reach and path finder for ships of `radius_px` pixels.
    pub fn for_radius(&mut self, map: &TileMap, radius_px: i64) -> (&Reach, &mut Pathfinder) {
        let i = match self.entries.iter().position(|e| e.0 == radius_px) {
            Some(i) => i,
            None => {
                self.entries.push((radius_px, Reach::build(map, radius_px), Pathfinder::new(radius_px)));
                self.entries.len() - 1
            }
        };
        let e = &mut self.entries[i];
        (&e.1, &mut e.2)
    }
}
