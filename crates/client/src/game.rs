//! The local game: one ship on one map, stepped at exactly 100 Hz.

use sim::map::TileMap;
use sim::player::Player;
use sim::settings::{ArenaSettings, ShipKind, ShipSettings};
use sim::ship::{Input, Ship};
use sim::{UNITS_PER_PIXEL, UNITS_PER_TILE};

/// Slowest speed after a wall bounce that still makes the bounce sound:
/// 3 tiles per second (nullspace C client, `kBounceSoundThreshold`), which
/// is 480 in the original speed unit (pixels per 10 s).
pub const BOUNCE_SOUND_SPEED: i64 = 3 * 16 * 10;

/// Seconds per simulation tick.
pub const TICK_SECONDS: f64 = 0.01;
/// Never run more than this many ticks in one frame (after a long pause the
/// game catches up this far, then carries on, instead of freezing).
const MAX_TICKS_PER_FRAME: u32 = 25;

pub struct Game {
    pub map: TileMap,
    pub arena: ArenaSettings,
    /// Settings for every ship, in `ShipKind::ALL` order.
    pub ships: [ShipSettings; 9],
    pub player: Player,
    pub tick: u64,
    /// Set when the ship hit a wall hard enough for the bounce sound;
    /// the caller plays it and clears this.
    pub bounce_sound: bool,
    accumulator: f64,
}

impl Game {
    /// Enter in a Warbird at a start position (SVS settings).
    #[cfg(test)]
    pub fn new(map: TileMap) -> Self {
        Self::with(map, ShipKind::Warbird, None)
    }

    /// Enter in ship `kind`; with `near`, at the open spot nearest to that
    /// tile instead of a start position (developer option for screenshots).
    pub fn with(map: TileMap, kind: ShipKind, near: Option<(i64, i64)>) -> Self {
        let ships = ShipKind::ALL.map(ShipSettings::svs);
        let player = Player::new(kind, 0, &ships[kind.index()]);
        let mut game = Self {
            map,
            arena: ArenaSettings::svs(),
            ships,
            player,
            tick: 0,
            bounce_sound: false,
            accumulator: 0.0,
        };
        // The ship appears on the first tick.
        game.run_tick(Input::default());
        if let Some(near) = near {
            game.player.ship = spawn(&game.map, game.settings(), near);
        }
        game
    }

    /// The current ship's kind.
    pub fn kind(&self) -> ShipKind {
        self.player.kind
    }

    /// The current ship's settings.
    pub fn settings(&self) -> &ShipSettings {
        &self.ships[self.player.kind.index()]
    }

    /// The ship (also while dead: then it shows where it died).
    pub fn ship(&self) -> &Ship {
        &self.player.ship
    }

    /// Run exactly one tick.
    pub fn run_tick(&mut self, input: Input) {
        let settings = self.ships[self.player.kind.index()];
        self.player.tick(
            input,
            &settings,
            &self.arena,
            &self.map,
            self.tick as u32,
            1,
        );
        let ship = &self.player.ship;
        if self.player.in_game && ship.bounced {
            let speed_sq = ship.vx * ship.vx + ship.vy * ship.vy;
            if speed_sq >= BOUNCE_SOUND_SPEED * BOUNCE_SOUND_SPEED {
                self.bounce_sound = true;
            }
        }
        self.tick += 1;
    }

    /// Advance by `seconds` of real time with the controls held this frame.
    /// Returns how many ticks ran.
    pub fn advance(&mut self, seconds: f64, input: Input) -> u32 {
        self.accumulator += seconds;
        let mut ran = 0;
        while self.accumulator >= TICK_SECONDS && ran < MAX_TICKS_PER_FRAME {
            self.run_tick(input);
            self.accumulator -= TICK_SECONDS;
            ran += 1;
        }
        if ran == MAX_TICKS_PER_FRAME {
            self.accumulator = 0.0;
        }
        ran
    }

    /// Switch ship (Esc then 1-9): the new ship appears at a start
    /// position on the next tick, with full energy.
    pub fn change_ship(&mut self, kind: ShipKind) {
        self.player.change_ship(kind);
    }

    /// Current speed in the original unit (pixels per 10 seconds).
    pub fn speed(&self) -> i64 {
        let s = self.ship();
        sim::isqrt((s.vx * s.vx + s.vy * s.vy) as u128) as i64
    }
}

/// The open spot nearest to tile `near` with room for the ship.
/// (Used only for the SSR_START developer option; normal starts use the
/// original rules in `sim::spawn`.)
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
    fn hard_wall_hits_ask_for_the_bounce_sound() {
        let mut g = svs_game();
        // Fly straight up at full speed until hitting something.
        let up = Input {
            forward: true,
            ..Input::default()
        };
        let mut ticks = 0;
        while !g.bounce_sound && ticks < 3000 {
            g.run_tick(up);
            ticks += 1;
        }
        assert!(g.bounce_sound, "never hit a wall");
        // A slow touch makes no sound.
        g.bounce_sound = false;
        g.player.ship.vx = 0;
        g.player.ship.vy = -100;
        let mut touched = false;
        for _ in 0..3000 {
            g.run_tick(Input::default());
            if g.player.ship.bounced {
                touched = true;
                break;
            }
        }
        assert!(touched);
        assert!(!g.bounce_sound);
    }

    #[test]
    fn dies_and_comes_back_after_enter_delay() {
        let mut g = svs_game();
        let arena = g.arena;
        g.player.kill(&arena);
        // EnterDelay 200 + the 72-tick explosion.
        let mut ticks = 0;
        while g.player.is_dead() {
            g.run_tick(Input::default());
            ticks += 1;
        }
        assert_eq!(ticks, 272);
        assert!(g.player.in_game && g.ship().is_max_energy());
    }

    #[test]
    fn spawn_is_clear_of_walls_and_flying_works() {
        let mut g = svs_game();
        let start = g.ship().pixel_pos();
        let fwd = Input {
            forward: true,
            ..Input::default()
        };
        for _ in 0..50 {
            g.advance(0.02, fwd);
        }
        assert!(g.speed() > 0);
        assert_ne!(g.ship().pixel_pos(), start);
        g.change_ship(ShipKind::Javelin);
        g.run_tick(fwd);
        assert_eq!((g.kind(), g.speed()), (ShipKind::Javelin, 0));
        assert!(g.ship().is_max_energy());
    }
}
