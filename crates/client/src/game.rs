//! The local game: one ship on one map, stepped at exactly 100 Hz.

use sim::map::TileMap;
use sim::settings::{ArenaSettings, ShipKind, ShipSettings};
use sim::ship::{step, Input, Ship};
use sim::{UNITS_PER_PIXEL, UNITS_PER_TILE};

/// Seconds per simulation tick.
pub const TICK_SECONDS: f64 = 0.01;
/// Never run more than this many ticks in one frame (after a long pause the
/// game catches up this far, then carries on, instead of freezing).
const MAX_TICKS_PER_FRAME: u32 = 25;

pub struct Game {
    pub map: TileMap,
    pub arena: ArenaSettings,
    pub kind: ShipKind,
    pub settings: ShipSettings,
    pub ship: Ship,
    pub tick: u64,
    accumulator: f64,
}

impl Game {
    pub fn new(map: TileMap) -> Self {
        Self::new_at(map, (512, 512))
    }

    /// Start at the open spot nearest to tile `near`.
    pub fn new_at(map: TileMap, near: (i64, i64)) -> Self {
        let kind = ShipKind::Warbird;
        let settings = ShipSettings::svs(kind);
        let ship = spawn(&map, &settings, near);
        Self {
            map,
            arena: ArenaSettings::svs(),
            kind,
            settings,
            ship,
            tick: 0,
            accumulator: 0.0,
        }
    }

    /// Advance by `seconds` of real time with the controls held this frame.
    /// Returns how many ticks ran.
    pub fn advance(&mut self, seconds: f64, input: Input) -> u32 {
        self.accumulator += seconds;
        let mut ran = 0;
        while self.accumulator >= TICK_SECONDS && ran < MAX_TICKS_PER_FRAME {
            step(
                &mut self.ship,
                input,
                &self.settings,
                &self.arena,
                &self.map,
            );
            self.accumulator -= TICK_SECONDS;
            self.tick += 1;
            ran += 1;
        }
        if ran == MAX_TICKS_PER_FRAME {
            self.accumulator = 0.0;
        }
        ran
    }

    /// Switch ship (like pressing 1-8 in the original): a fresh ship of the
    /// new kind at the same spot.
    pub fn change_ship(&mut self, kind: ShipKind) {
        let (px, py) = self.ship.pixel_pos();
        self.kind = kind;
        self.settings = ShipSettings::svs(kind);
        self.ship = Ship::spawn(&self.settings, px, py);
    }

    /// Current speed in the original unit (pixels per 10 seconds).
    pub fn speed(&self) -> i64 {
        sim::isqrt((self.ship.vx * self.ship.vx + self.ship.vy * self.ship.vy) as u128) as i64
    }
}

/// The open spot nearest to tile `near` with room for the ship.
/// (Proper spawn rules come with the server in Milestone 3.)
pub fn spawn(map: &TileMap, settings: &ShipSettings, near: (i64, i64)) -> Ship {
    let r = (settings.radius_pixels() + 16) * UNITS_PER_PIXEL;
    for ring in 0i64..512 {
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                if dx.abs() != ring && dy.abs() != ring {
                    continue;
                }
                let ship = Ship::spawn(settings, (near.0 + dx) * 16 + 8, (near.1 + dy) * 16 + 8);
                let (x0, x1) = ((ship.x - r) / UNITS_PER_TILE, (ship.x + r) / UNITS_PER_TILE);
                let (y0, y1) = ((ship.y - r) / UNITS_PER_TILE, (ship.y + r) / UNITS_PER_TILE);
                if (y0..=y1).all(|y| (x0..=x1).all(|x| !map.is_solid(x, y))) {
                    return ship;
                }
            }
        }
    }
    Ship::spawn(settings, 512 * 16, 512 * 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svs_game() -> Game {
        Game::new(TileMap::from_lvl(include_bytes!("../../../assets/maps/svs.lvl")).unwrap())
    }

    #[test]
    fn runs_exactly_100_ticks_per_second_at_any_frame_rate() {
        for fps in [30.0, 60.0, 144.0, 240.0] {
            let mut g = svs_game();
            let frames = fps as u32 * 3;
            for _ in 0..frames {
                g.advance(1.0 / fps, Input::default());
            }
            assert!((299..=300).contains(&g.tick), "fps {fps}: {} ticks", g.tick);
        }
    }

    #[test]
    fn long_pause_catches_up_a_little_then_carries_on() {
        let mut g = svs_game();
        assert_eq!(g.advance(5.0, Input::default()), MAX_TICKS_PER_FRAME);
        assert_eq!(g.advance(0.0, Input::default()), 0);
    }

    #[test]
    fn spawn_is_clear_of_walls_and_flying_works() {
        let mut g = svs_game();
        let start = g.ship.pixel_pos();
        let fwd = Input {
            forward: true,
            ..Input::default()
        };
        for _ in 0..50 {
            g.advance(0.02, fwd);
        }
        assert!(g.speed() > 0);
        assert_ne!(g.ship.pixel_pos(), start);
        g.change_ship(ShipKind::Javelin);
        assert_eq!((g.kind, g.speed()), (ShipKind::Javelin, 0));
    }
}
