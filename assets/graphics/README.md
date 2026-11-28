# Built-in graphics

Original SubSpace / Continuum default graphics, supplied by the project
owner (2026-11-28) from their Continuum installation. Built into the
client so it works with no setup; a `graphics` folder next to the program
overrides any of them (ship packs, custom tilesets).

| File | Picture | Layout (columns x rows of frames) | Animation |
|---|---|---|---|
| `tiles.bm2` | map tiles 1-190 | 19 x 10, 16 px | - |
| `ships.bm2` | the 8 ships, 40 directions | 10 x 32, 36 px (4 rows per ship) | - |
| `over1.bm2` | small asteroid (tile 216) | 15 x 2, 16 px | 30 frames / 150 ticks |
| `over2.bm2` | large asteroid (217, 2x2 tiles) | 10 x 3, 32 px | 30 frames / 150 ticks |
| `over3.bm2` | small asteroid 2 (218) | 15 x 2, 16 px | 30 frames / 150 ticks |
| `over4.bm2` | space station (219, 6x6) | 5 x 2, 96 px | 10 frames / 100 ticks |
| `over5.bm2` | wormhole (220, 5x5) | 4 x 6, 80 px | 24 frames / 250 ticks |
| `goal.bm2` | goal (172) | 9 x 2, 16 px (row 0 own team, row 1 enemy) | 9 frames / 50 ticks |
| `tallfont.bm2` | text font (menus, lists) | 48 x 16 characters of 8 x 12 px; chars 32-127, 2 rows per colour, 8 colours: white, green, blue, red, yellow, purple, orange, pink | - |
| `nightwasp.png` | the Nightwasp, a 9th ship removed from early SubSpace | 10 x 4, 36 px (one ship) | - |
| `flag.bm2` | flag (170) | 10 x 2, 16 px | 10 frames / 100 ticks |

Pure black is see-through. Timings follow the nullspace-rs reference client.

Also stored for Milestone 4 (weapons, prizes, HUD), layouts to be confirmed
when they are wired in: `bullets`, `bombs`, `mines`, `shrapnel`,
`explode0/1/2`, `empburst`, `repel`, `rocket`, `prizes`, `exhaust`, `warp`,
`spark`, `trail`, `wall` (bricks), `turret`, `turret2`, `shield`, `super`,
`bombflsh`, `warppnt`, `powerb`, `colors`, `engyfont`, `hlthbar`,
`dropflag`, `icondoor`, `Icons`, `gradient`, `spectate`, `king`, `kingex`,
`ssshield`, `led`, `radarh`, `radarv`, `disp`, `damage` (all `.bm2`).

`nightwasp.png` comes from the owner's archive `old125ships/ships.bm2`
(SubSpace 1.25, dated 1997-08-30), whose `installation.txt` says the
Spider slot holds the Nightwasp; rows 8-11 of that sheet.
