//! Doors (tiles 162-169) opening and closing, as Continuum does.
//!
//! Source: plushmonkey's zero (MIT), `Map::UpdateDoors` and
//! `Map::SeedDoors`:
//! - Every `[Door] DoorDelay` ticks a new 8-bit door seed is made; door
//!   type *n* (tile 162 + *n*) is closed when bit *n* of the seed is set.
//! - `DoorMode` -2: the seed is the next number of the door random
//!   generator; -1: a weighted mix of seven numbers (doors 0 and 4 move
//!   together, see [`weighted`]); 0-255: that fixed value.
//! - Catching up: at most 100 changes at once.
//! - A ship overlapping a door that closes is warped to a start position.
//! - The door random generator is seeded by the server (here: the local
//!   seed source, see `World::step`).

use crate::rng::VieRng;
use crate::settings::ArenaSettings;

/// Door state of an arena.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Doors {
    pub rng: VieRng,
    /// Tick of the last door change.
    pub last_seed_tick: u32,
}

impl Default for Doors {
    fn default() -> Self {
        Self {
            rng: VieRng::new(0),
            last_seed_tick: 0,
        }
    }
}

/// The `DoorMode` -1 seed from seven random numbers (zero's table: each
/// number's remainder decides one bit; doors 0 and 4 share one).
pub fn weighted(rng: &mut VieRng) -> u8 {
    let mut n = [0i64; 7];
    for v in &mut n {
        *v = rng.next() as i32 as i64;
    }
    let bit = |v: i64, m: i64, b: u8| if v % m != 0 { b } else { 0 };
    bit(n[6], 16, 0x80)
        | bit(n[5], 8, 0x40)
        | bit(n[4], 4, 0x20)
        | bit(n[3], 16, 0x08)
        | bit(n[2], 8, 0x04)
        | bit(n[1], 4, 0x02)
        | bit(n[0], 2, 0x11)
}

impl Doors {
    /// Start over with a seed from the server at `tick`.
    pub fn reseed(&mut self, seed: i32, tick: u32) {
        self.rng = VieRng::new(seed);
        self.last_seed_tick = tick;
    }

    /// The door changes due by `tick`; returns the new closed-doors bits
    /// (bit n = tile 162 + n closed) if any change happened.
    pub fn tick(&mut self, arena: &ArenaSettings, tick: u32) -> Option<u8> {
        let delay = (arena.door_delay as i32).max(1) as u32;
        let count = (tick.wrapping_sub(self.last_seed_tick) / delay).min(100);
        let mut closed = None;
        for _ in 0..count {
            let seed = match arena.door_mode {
                -2 => self.rng.next() as u8,
                -1 => weighted(&mut self.rng),
                m if m >= 0 => m as u8,
                _ => self.rng.seed as u8,
            };
            closed = Some(seed);
            self.last_seed_tick = self.last_seed_tick.wrapping_add(delay);
        }
        closed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::TileMap;
    use crate::settings::{ArenaSettings, ShipKind};
    use crate::ship::Input;
    use crate::world::{Event, World};
    use crate::UNITS_PER_TILE;

    fn arena(delay: i16, mode: i16) -> ArenaSettings {
        let mut a = ArenaSettings::svs();
        a.door_delay = delay;
        a.door_mode = mode;
        a
    }

    #[test]
    fn door_modes_match_continuum() {
        // Fixed modes: the value itself, every change.
        for m in [0i16, 5, 255] {
            let mut d = Doors::default();
            assert_eq!(d.tick(&arena(100, m), 100), Some(m as u8));
        }
        // -2: the generator's numbers, cut to 8 bits.
        let mut d = Doors::default();
        d.reseed(1234, 0);
        let mut r = VieRng::new(1234);
        let want: Vec<u8> = (0..10).map(|_| r.next() as u8).collect();
        let got: Vec<u8> = (1..=10)
            .map(|k| d.tick(&arena(100, -2), k * 100).unwrap())
            .collect();
        assert_eq!(got, want);
        // -1: seven numbers each; bit 4 always moves with bit 0.
        let mut d = Doors::default();
        d.reseed(99, 0);
        let mut r = VieRng::new(99);
        for k in 1..=50 {
            let want = weighted(&mut r);
            let got = d.tick(&arena(100, -1), k * 100).unwrap();
            assert_eq!(got, want);
            assert_eq!(got & 1 != 0, got & 0x10 != 0);
        }
    }

    #[test]
    fn weighted_matches_zeros_table_by_hand() {
        // Seed 1: the first seven numbers of the generator, worked by hand
        // with zero's masks (remainders 2, 4, 8, 16, 4, 8, 16).
        let mut r = VieRng::new(1);
        let n: Vec<u32> = (0..7).map(|_| r.next()).collect();
        let mut want = 0u8;
        let rules = [
            (2, 0x11),
            (4, 0x02),
            (8, 0x04),
            (16, 0x08),
            (4, 0x20),
            (8, 0x40),
            (16, 0x80),
        ];
        for (v, (m, b)) in n.iter().zip(rules) {
            if *v as i64 % m != 0 {
                want |= b;
            }
        }
        assert_eq!(weighted(&mut VieRng::new(1)), want);
    }

    #[test]
    fn doors_change_every_door_delay() {
        let a = arena(400, -1); // SVS
        let mut d = Doors::default();
        d.reseed(7, 0);
        assert_eq!(d.tick(&a, 399), None);
        assert!(d.tick(&a, 400).is_some());
        assert_eq!(d.tick(&a, 799), None);
        assert!(d.tick(&a, 800).is_some());
        // Catching up after a long gap: at most 100 changes.
        let mut d = Doors::default();
        d.tick(&a, 400 * 1000);
        assert_eq!(d.last_seed_tick, 400 * 100);
    }

    fn door_world() -> World {
        let mut map = TileMap::empty();
        for y in 0..1024 {
            map.set(520, y, 162); // a wall of type-0 doors across the map
        }
        let mut w = World::new(map);
        w.arena.door_delay = 100;
        w.arena.door_mode = 0; // all open
        w
    }

    #[test]
    fn closed_door_blocks_open_door_lets_through() {
        let mut w = door_world();
        assert!(w.map.is_solid(520, 500), "closed before the first change");
        let mut changed = false;
        for _ in 0..101 {
            w.step(&[]);
            changed |= w.events.contains(&Event::DoorsChanged);
        }
        assert!(!w.map.is_solid(520, 500), "DoorMode 0: every door open");
        assert!(changed);
        w.arena.door_mode = 1; // type 0 closed
        for _ in 0..100 {
            w.step(&[]);
        }
        assert!(w.map.is_solid(520, 500));
        let _ = ShipKind::Warbird;
    }

    #[test]
    fn ship_inside_closing_door_is_warped_to_a_start() {
        let mut w = door_world();
        w.add_player(ShipKind::Warbird, 0);
        for _ in 0..101 {
            w.step(&[Input::NONE]); // doors open
        }
        let s = &mut w.players[0].ship;
        s.x = 520 * UNITS_PER_TILE + UNITS_PER_TILE / 2;
        s.y = 500 * UNITS_PER_TILE;
        s.vx = 0;
        s.vy = 0;
        w.arena.door_mode = 1; // the doors close
        let mut warped = false;
        for _ in 0..100 {
            w.step(&[Input::NONE]);
            warped |= w.events.contains(&Event::Warped { player: 0 });
        }
        assert!(warped, "warped out of the closing door");
        let x = w.players[0].ship.x / UNITS_PER_TILE;
        assert_ne!(x, 520);
    }
}
