# Test data

Real files from the original game, used by automated tests.

- `svs/svs.cfg`: settings of a standard SubSpace (SVS) zone, supplied by the
  project owner (2026-11-28). The `sim` tests check the built-in SVS defaults
  against it.
- `svs/svs.lvl`: the SVS map, supplied by the project owner (2026-11-28).
  Plain `.lvl` (no embedded tileset): 30 903 tile records, 4 bytes each
  (x: 12 bits, y: 12 bits, tile id: 8 bits, little-endian). For the
  Milestone 2 map loader tests.
