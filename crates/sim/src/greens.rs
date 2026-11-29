//! Prizes on the map ("greens"): where and when they appear, how long they
//! last, and picking them up.
//!
//! Rules from plushmonkey's nullspace (C++, MIT licence; see
//! `THIRD_PARTY_NOTICES.md`), cross-checked against nullspace-rs
//! `prize.rs` `PrizeManager` (no licence: read for the rules only).
//!
//! - Every `PrizeDelay` ticks, `PrizeHideCount` spots are tried in a square
//!   around the map centre, `MinimumVirtual + UpgradeVirtual x players`
//!   tiles wide. Each spot gets a random prize (one in
//!   `PrizeNegativeFactor` is a bad one) lasting `PrizeMinExist` to
//!   `PrizeMaxExist` ticks; it is placed if the tile is empty and there are
//!   fewer than `PrizeFactor x players / 1000` greens.
//! - The random numbers come from a seed the server sends (the same for
//!   everyone, so all players see the same greens); after each round the
//!   seed moves on. Until the server exists the game picks the seed.
//! - A ship touching a green gets its prize and one more bounty.

use crate::map::TileMap;
use crate::rng::VieRng;
use crate::settings::ArenaSettings;
use crate::{UNITS_PER_PIXEL, UNITS_PER_TILE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Green {
    pub x: i64,
    pub y: i64,
    /// Prize id; negative = the bad version.
    pub prize_id: i32,
    pub remaining_ticks: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Greens {
    pub list: Vec<Green>,
    /// No greens until a seed is set.
    pub seed: Option<i32>,
    counter: u32,
}

/// A ship that may pick up greens this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Collector {
    pub id: u16,
    pub x: i64,
    pub y: i64,
    /// Ship radius in pixels.
    pub radius: i64,
}

impl Greens {
    /// Start (or restart) the green sequence from `seed`.
    pub fn set_seed(&mut self, seed: i32) {
        self.seed = Some(seed);
        self.counter = 0;
    }

    /// One tick: pickups, expiry, then (every `PrizeDelay` ticks) a spawn
    /// round. Returns the pickups as `(player, prize_id)`.
    pub fn tick(
        &mut self,
        collectors: &[Collector],
        arena: &ArenaSettings,
        map: &TileMap,
        player_count: u32,
    ) -> Vec<(u16, i32)> {
        let mut taken = Vec::new();
        for c in collectors {
            let r = c.radius * UNITS_PER_PIXEL;
            for g in &mut self.list {
                if g.remaining_ticks == 0 {
                    continue;
                }
                let (gx0, gy0) = (g.x * UNITS_PER_TILE, g.y * UNITS_PER_TILE);
                let (gx1, gy1) = (gx0 + UNITS_PER_TILE, gy0 + UNITS_PER_TILE);
                let hit = c.x + r > gx0 && c.x - r < gx1 && c.y + r > gy0 && c.y - r < gy1;
                if hit {
                    taken.push((c.id, g.prize_id));
                    g.remaining_ticks = 0;
                }
            }
        }
        for g in &mut self.list {
            g.remaining_ticks = g.remaining_ticks.saturating_sub(1);
        }
        self.list.retain(|g| g.remaining_ticks > 0);
        self.spawn(arena, map, player_count);
        taken
    }

    fn spawn(&mut self, arena: &ArenaSettings, map: &TileMap, player_count: u32) {
        let Some(seed) = self.seed else { return };
        let a = &arena.weapons;
        self.counter = self.counter.wrapping_add(1);
        let max = (a.prize_factor.max(0) as u32 * player_count / 1000) as usize;
        if a.prize_delay <= 0 || self.counter < a.prize_delay as u32 {
            return;
        }
        let extent = (a.minimum_virtual as i64 + a.upgrade_virtual as i64 * player_count as i64)
            .clamp(3, 1024) as u32;
        let mut rng = VieRng::new(seed);
        for _ in 0..a.prize_hide_count {
            let rx = rng.next();
            let ry = rng.next();
            let x = ((rx % (extent - 2)) + 1 + (1024 - extent) / 2) as i64;
            let y = ((ry % (extent - 2)) + 1 + (1024 - extent) / 2) as i64;
            let prize_id = crate::prize::generate_prize_id(arena, &mut rng, true);
            let range = (a.prize_max_exist as i32 - a.prize_min_exist as i32).max(0) as u32;
            let duration = rng.next() % (range + 1) + a.prize_min_exist as u32;
            if self.list.len() < max && map.get(x, y) == 0 {
                self.list.push(Green {
                    x,
                    y,
                    prize_id,
                    remaining_ticks: duration,
                });
            }
        }
        self.set_seed(rng.seed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svs_one_player_gets_one_green_near_the_centre() {
        let arena = ArenaSettings::svs();
        let map = TileMap::empty();
        let mut g = Greens::default();
        // No seed, no greens.
        for _ in 0..1000 {
            g.tick(&[], &arena, &map, 1);
        }
        assert!(g.list.is_empty());
        g.set_seed(1234);
        // The first round comes after PrizeDelay (300) ticks.
        for _ in 0..299 {
            g.tick(&[], &arena, &map, 1);
        }
        assert!(g.list.is_empty());
        g.tick(&[], &arena, &map, 1);
        // PrizeFactor 1000: one green per player.
        assert_eq!(g.list.len(), 1);
        let green = g.list[0];
        // Square of 256 + 6 = 262 tiles around the centre.
        let lo = (1024 - 262) / 2;
        assert!((lo..lo + 262).contains(&green.x) && (lo..lo + 262).contains(&green.y));
        assert!((3999..=8000).contains(&green.remaining_ticks));
        assert!(green.prize_id != 0);
    }

    #[test]
    fn more_players_more_greens_and_they_expire() {
        let mut arena = ArenaSettings::svs();
        arena.weapons.prize_min_exist = 500;
        arena.weapons.prize_max_exist = 500;
        let map = TileMap::empty();
        let mut g = Greens::default();
        g.set_seed(99);
        for _ in 0..300 * 10 {
            g.tick(&[], &arena, &map, 20);
            assert!(g.list.len() <= 20);
        }
        assert!(g.list.len() > 1);
        // Stop spawning; all expire within their lifetime.
        arena.weapons.prize_delay = 0;
        for _ in 0..500 {
            g.tick(&[], &arena, &map, 20);
        }
        assert!(g.list.is_empty());
    }

    #[test]
    fn greens_only_on_empty_tiles() {
        let arena = ArenaSettings::svs();
        let mut map = TileMap::empty();
        for y in 0..1024 {
            for x in 0..1024 {
                map.set(x, y, 1);
            }
        }
        let mut g = Greens::default();
        g.set_seed(5);
        for _ in 0..3000 {
            g.tick(&[], &arena, &map, 30);
        }
        assert!(g.list.is_empty());
    }

    #[test]
    fn touching_a_green_takes_it() {
        let arena = ArenaSettings::svs();
        let map = TileMap::empty();
        let mut g = Greens::default();
        g.list.push(Green {
            x: 500,
            y: 500,
            prize_id: 8,
            remaining_ticks: 100,
        });
        // A ship (radius 14) whose edge is just short of the tile: nothing.
        let far = Collector {
            id: 0,
            x: (500 * 16 - 14) * 1000,
            y: 500 * 16 * 1000,
            radius: 14,
        };
        assert!(g.tick(&[far], &arena, &map, 1).is_empty());
        let near = Collector {
            x: far.x + 1,
            ..far
        };
        assert_eq!(g.tick(&[near], &arena, &map, 1), vec![(0, 8)]);
        assert!(g.list.is_empty());
    }

    #[test]
    fn same_seed_same_greens() {
        let arena = ArenaSettings::svs();
        let map = TileMap::from_lvl(include_bytes!("../../../testdata/svs/svs.lvl")).unwrap();
        let run = || {
            let mut g = Greens::default();
            g.set_seed(42);
            for _ in 0..3000 {
                g.tick(&[], &arena, &map, 10);
            }
            g.list
        };
        assert_eq!(run(), run());
    }
}
