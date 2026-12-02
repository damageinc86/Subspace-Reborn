# Hangar pictures

- `back.png`: the owner's "Hangar 18" (2026-12-01), a top-down hangar deck
  on a see-through background (the game draws its starfield behind it).
  1 picture pixel = 1 game pixel.
- `layout.txt`: the picture's size, the deck outline the ship flies inside
  (its walls and the blue barrier are outside it), the parked ships and the
  four stations (see `crates/client/src/hangar/layout.rs`).

A `hangar` folder next to the program overrides either file.
