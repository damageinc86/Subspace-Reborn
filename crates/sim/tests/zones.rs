//! Fly every ship of every real zone's settings on the real SVS map.
//!
//! The settings files in `testdata/` range from the 1990s CD to modern
//! zones with very fast, very bouncy or very small ships. For each ship we
//! fly a long random path with its starting values and again with its fully
//! upgraded ("Maximum") values, and check the built-in rules hold: the ship
//! never ends up inside a wall or outside the map, its speed never exceeds
//! its limit (higher with the afterburner), energy follows the afterburner
//! and recharge rules and never passes the ship's maximum, and the same
//! inputs always give the same flight.

use sim::cfg::Cfg;
use sim::map::TileMap;
use sim::settings::{ArenaSettings, ShipKind, ShipSettings};
use sim::ship::{step, Input, Ship};
use sim::{UNITS_PER_PIXEL, UNITS_PER_TILE};

const ZONES: &[(&str, &str)] = &[
    ("svs", include_str!("../../../testdata/svs/svs.cfg")),
    (
        "cd/hello-dolly",
        include_str!("../../../testdata/original-cd/hello-dolly.cfg"),
    ),
    (
        "cd/alpha-zone",
        include_str!("../../../testdata/original-cd/alpha-zone.cfg"),
    ),
    (
        "cd/jolly-roger",
        include_str!("../../../testdata/original-cd/jolly-roger.cfg"),
    ),
    (
        "cd/mafia",
        include_str!("../../../testdata/original-cd/mafia.cfg"),
    ),
    (
        "cd/castle",
        include_str!("../../../testdata/original-cd/castle.cfg"),
    ),
    ("deva", include_str!("../../../testdata/modern/deva.conf")),
    (
        "powerball-isoj",
        include_str!("../../../testdata/modern/powerball-isoj.conf"),
    ),
    (
        "death-star-battle-sscu",
        include_str!("../../../testdata/modern/death-star-battle-sscu.conf"),
    ),
    (
        "aswz-isoj",
        include_str!("../../../testdata/modern/aswz-isoj.conf"),
    ),
    ("t3g", include_str!("../../../testdata/modern/t3g.conf")),
    (
        "17th-parallel-isoj",
        include_str!("../../../testdata/modern/17th-parallel-isoj.conf"),
    ),
    (
        "svs-modern",
        include_str!("../../../testdata/modern/svs-modern.conf"),
    ),
    (
        "chaos-svs-sscxx",
        include_str!("../../../testdata/modern/chaos-svs-sscxx.conf"),
    ),
    (
        "battlestar-galactica",
        include_str!("../../../testdata/modern/battlestar-galactica.conf"),
    ),
    (
        "deva-strikeball",
        include_str!("../../../testdata/modern/deva-strikeball.conf"),
    ),
    (
        "eg-super-ships",
        include_str!("../../../testdata/modern/eg-super-ships.conf"),
    ),
    (
        "hyperspace-ssce",
        include_str!("../../../testdata/modern/hyperspace-ssce.conf"),
    ),
    (
        "omega-fire-sscx",
        include_str!("../../../testdata/modern/omega-fire-sscx.conf"),
    ),
    (
        "redstar-sscb",
        include_str!("../../../testdata/modern/redstar-sscb.conf"),
    ),
    ("t3", include_str!("../../../testdata/modern/t3.conf")),
    (
        "zone66",
        include_str!("../../../testdata/modern/zone66.conf"),
    ),
    (
        "deva-bombardment",
        include_str!("../../../testdata/modern/deva-bombardment.conf"),
    ),
    (
        "deva-the-abyss-base-wars",
        include_str!("../../../testdata/modern/deva-the-abyss-base-wars.conf"),
    ),
];

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn overlaps_wall(map: &TileMap, ship: &Ship, radius: i64) -> bool {
    let r = radius * UNITS_PER_PIXEL;
    let (x0, x1) = ((ship.x - r) / UNITS_PER_TILE, (ship.x + r) / UNITS_PER_TILE);
    let (y0, y1) = ((ship.y - r) / UNITS_PER_TILE, (ship.y + r) / UNITS_PER_TILE);
    (y0..=y1).any(|ty| (x0..=x1).any(|tx| map.is_solid(tx, ty)))
}

/// An open spot near the middle of the map with room for the ship.
fn free_spawn(map: &TileMap, settings: &ShipSettings) -> Ship {
    for ring in 0i64..200 {
        for dy in -ring..=ring {
            for dx in -ring..=ring {
                let (tx, ty) = (512 + dx, 512 + dy);
                let ship = Ship::spawn(settings, tx * 16 + 8, ty * 16 + 8);
                if !overlaps_wall(map, &ship, settings.radius_pixels() + 16) {
                    return ship;
                }
            }
        }
    }
    panic!("no free spawn");
}

fn fly(
    map: &TileMap,
    arena: &ArenaSettings,
    settings: &ShipSettings,
    upgraded: bool,
    seed: u64,
) -> Vec<Ship> {
    let mut ship = free_spawn(map, settings);
    if upgraded {
        ship.rotation_rate = settings.maximum_rotation;
        ship.thrust = settings.maximum_thrust;
        ship.speed = settings.maximum_speed;
        ship.max_energy = settings.maximum_energy as u32 * 1000;
        ship.energy = ship.max_energy;
        ship.recharge = settings.maximum_recharge as u32;
    }
    let mut rng = Lcg(seed);
    let mut input = Input::default();
    let mut trail = Vec::with_capacity(4000);
    for t in 0..4000 {
        if t % 25 == 0 {
            let r = rng.next();
            input = Input {
                forward: !r.is_multiple_of(4), // mostly thrusting, to hit walls hard
                backward: r & 0x30 == 0x30,
                left: r & 0x40 != 0,
                right: r & 0x80 != 0,
                afterburner: r & 0x300 == 0x300,
                ..Input::NONE
            };
        }
        let before = ship.energy;
        step(&mut ship, input, settings, arena, map);
        assert!(ship.energy <= ship.max_energy, "energy over max: {ship:?}");
        if ship.afterburner {
            let cost = settings.afterburner_energy as u32;
            assert!(before > cost, "afterburner without energy: {ship:?}");
            let expected = (before - cost + ship.recharge).min(ship.max_energy);
            assert_eq!(ship.energy, expected, "{ship:?}");
        }
        trail.push(ship);
    }
    trail
}

/// Within a wormhole's pull (squared pixel distance + 1 < |Gravity| x 1000).
fn near_wormhole(map: &TileMap, ship: &sim::ship::Ship, gravity: i16) -> bool {
    let (px, py) = (ship.x / 1000, ship.y / 1000);
    map.objects
        .iter()
        .filter(|o| o.id == sim::map::TILE_WORMHOLE)
        .any(|o| {
            let (dx, dy) = ((o.x + 2) * 16 + 8 - px, (o.y + 2) * 16 + 8 - py);
            dx * dx + dy * dy + 1 < (gravity as i64).abs() * 1000
        })
}

#[test]
fn every_zone_every_ship_flies_by_the_rules() {
    let map = TileMap::from_lvl(include_bytes!("../../../testdata/svs/svs.lvl")).unwrap();
    let mut flights = 0;
    let mut bounces = 0;
    for (zone, cfg) in ZONES {
        let cfg = Cfg::parse(cfg);
        let arena = ArenaSettings::from_cfg(&cfg);
        for kind in ShipKind::ALL {
            let Some(settings) = ShipSettings::from_cfg(&cfg, kind) else {
                continue; // 1990s files have no Shark
            };
            for upgraded in [false, true] {
                let seed = flights as u64 + 1;
                let trail = fly(&map, &arena, &settings, upgraded, seed);
                // Initial values are capped at Maximum when the ship spawns;
                // the afterburner allows MaximumSpeed.
                let normal = if upgraded {
                    settings.maximum_speed
                } else {
                    settings.initial_speed.min(settings.maximum_speed)
                } as i64;
                let r = settings.radius_pixels();
                for (t, ship) in trail.iter().enumerate() {
                    let what = format!("{zone} {kind:?} upgraded={upgraded} tick {t}: {ship:?}");
                    assert!(!overlaps_wall(&map, ship, r), "inside a wall: {what}");
                    let mut limit = if ship.afterburner {
                        settings.maximum_speed as i64
                    } else {
                        normal
                    };
                    // Near a wormhole, GravityTopSpeed more is allowed (the
                    // pull is felt where the previous tick ended).
                    let prev = if t > 0 { &trail[t - 1] } else { ship };
                    if near_wormhole(&map, prev, settings.weapons.gravity)
                        || near_wormhole(&map, ship, settings.weapons.gravity)
                    {
                        limit = (limit as u32)
                            .wrapping_add_signed(settings.weapons.gravity_top_speed as i32)
                            as i64;
                    }
                    assert!(
                        ship.vx * ship.vx + ship.vy * ship.vy <= limit * limit,
                        "too fast: {what}"
                    );
                }
                // A velocity flip bigger than thrust can cause is a wall bounce.
                let big = 2 * settings.maximum_thrust as i64;
                for w in trail.windows(2) {
                    let flip = |a: i64, b: i64| a.abs() > big && a.signum() == -b.signum();
                    if flip(w[0].vx, w[1].vx) || flip(w[0].vy, w[1].vy) {
                        bounces += 1;
                    }
                }
                assert_eq!(
                    trail,
                    fly(&map, &arena, &settings, upgraded, seed),
                    "{zone} {kind:?}"
                );
                flights += 1;
            }
        }
    }
    // svs: 8 ships; 5 CD files: 7 ships each; 18 modern files: 8 ships; x2.
    assert_eq!(flights, (8 + 5 * 7 + 18 * 8) * 2);
    println!("{flights} flights, {bounces} wall bounces");
    assert!(
        bounces > flights * 5,
        "flights should hit walls often: {bounces}"
    );
}
