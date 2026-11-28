//! Game client.
//!
//! Placeholder: a flyable client arrives in Milestone 2 (see `docs/DESIGN.md`).
//! For now this runs the physics headlessly to show the build works.

use sim::map::TileMap;
use sim::settings::{ArenaSettings, ShipSettings};
use sim::ship::{step, Input, Ship};

fn main() {
    let settings = ShipSettings::default();
    let arena = ArenaSettings::default();
    let map = TileMap::empty();
    let mut ship = Ship::spawn(&settings, 512 * 16, 512 * 16);
    let input = Input {
        forward: true,
        ..Input::default()
    };
    for _ in 0..sim::TICKS_PER_SECOND {
        step(&mut ship, input, &settings, &arena, &map);
    }
    let (x, y) = ship.pixel_pos();
    println!(
        "Subspace Reborn {} - not playable yet (Milestone 2).",
        env!("CARGO_PKG_VERSION")
    );
    println!("Physics check: after 1 s of thrust the ship is at pixel ({x}, {y}).");
}
