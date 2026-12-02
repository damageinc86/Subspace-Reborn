# Hangar pictures

- `back.png`: the owner's "Hangar 18" (2026-12-01), a top-down hangar deck
  on a see-through background (the game draws its starfield behind it).
  1 picture pixel = 1 game pixel.
- `layout.txt`: the picture's size, the deck outline the ship flies inside
  (its walls and the blue barrier are outside it), the parked ships and the
  four stations (see `crates/client/src/hangar/layout.rs`).

A `hangar` folder next to the program overrides either file.

## Space around the hangar (not in this repository)

`layout.txt` also names a backdrop and two animations, drawn only when
their files are in the `hangar` folder next to the program:

- `hangar/backdrop.png`: the owner's blue/purple backdrop.
- `hangar/neptune/*.png` and `hangar/nebula/*.png`: frames from the
  **Pixel Space Complete Pack by CipriEnt** (https://ciprient.itch.io/pixel-space-complete-pack),
  bought by the owner. Its licence allows shipping them inside the released
  game but not uploading them to a public repository, so they are never
  committed here.

They live in the owner's **private** repository
`damageinc86/subspace-eternal-artwork-assets` (folder `hangar/`). The
release builder checks it out into `art/` (needs the `ART_TOKEN` secret, a
read-only key) and `crates/client/build.rs` bakes the files into the game.
Builds without it simply leave them out. Loose files in a `hangar` folder
next to the program still win over baked-in ones. Locally:
`SSR_ART_DIR=/path/to/art cargo build`.
