# Hangar pictures

- `back.png`: the hangar seen from above ("Retro Hangar 18 Ship Selection
  Bay"), supplied by the project owner (2026-11-29). Any size; the game
  stretches it to its 640 x 360 picture space.
- `layout.txt`: where the pad, parked ships, stations and moving parts
  sit on that picture (hand-written; see `crates/client/src/hangar/layout.rs`).
- `anims/*.png`, `front.png`: made by `tools/hangar-art/make_hangar.py`.

A `hangar` folder next to the program overrides any of these files.
