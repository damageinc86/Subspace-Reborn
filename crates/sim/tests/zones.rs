//! Fly every ship of every real zone's settings on the real SVS map.
//!
//! The settings files in `testdata/` range from the 1990s CD to modern
//! zones with very fast, very bouncy or very small ships. For each ship we
//! fly a long random path with its starting values and again with its fully
//! upgraded ("Maximum") values, and check the built-in rules hold: the ship
//! never ends up inside a wall or outside the map, its speed never exceeds
//! its limit, and the same inputs always give the same flight.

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

/// Minimal `.cfg` lookup (the real importer comes later). Missing = 0, and
/// values are stored as 16-bit numbers like the original settings.
fn value(cfg: &str, section: &str, key: &str) -> Option<u16> {
    let mut in_section = false;
    for line in cfg.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_section = line.eq_ignore_ascii_case(&format!("[{section}]"));
        } else if in_section {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case(key) {
                    return Some(v.trim().parse::<i64>().expect("number") as u16);
                }
            }
        }
    }
    None
}

fn ship_settings(cfg: &str, kind: ShipKind) -> Option<ShipSettings> {
    let s = kind.section_name();
    Some(ShipSettings {
        initial_rotation: value(cfg, s, "InitialRotation")?,
        maximum_rotation: value(cfg, s, "MaximumRotation")?,
        initial_thrust: value(cfg, s, "InitialThrust")?,
        maximum_thrust: value(cfg, s, "MaximumThrust")?,
        initial_speed: value(cfg, s, "InitialSpeed")?,
        maximum_speed: value(cfg, s, "MaximumSpeed")?,
        radius: value(cfg, s, "Radius").unwrap_or(0),
    })
}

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
            };
        }
        step(&mut ship, input, settings, arena, map);
        trail.push(ship);
    }
    trail
}

#[test]
fn every_zone_every_ship_flies_by_the_rules() {
    let map = TileMap::from_lvl(include_bytes!("../../../testdata/svs/svs.lvl")).unwrap();
    let mut flights = 0;
    let mut bounces = 0;
    for (zone, cfg) in ZONES {
        let arena = ArenaSettings {
            bounce_factor: value(cfg, "Misc", "BounceFactor").unwrap_or(0),
        };
        for kind in ShipKind::ALL {
            let Some(settings) = ship_settings(cfg, kind) else {
                continue; // 1990s files have no Shark
            };
            for upgraded in [false, true] {
                let seed = flights as u64 + 1;
                let trail = fly(&map, &arena, &settings, upgraded, seed);
                let limit = if upgraded {
                    settings.maximum_speed
                } else {
                    settings.initial_speed
                } as i64;
                let r = settings.radius_pixels();
                for (t, ship) in trail.iter().enumerate() {
                    let what = format!("{zone} {kind:?} upgraded={upgraded} tick {t}: {ship:?}");
                    assert!(!overlaps_wall(&map, ship, r), "inside a wall: {what}");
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
