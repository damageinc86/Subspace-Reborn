# Game-mode screen graphics (round timer, chevrons, victory/defeat) — design

Size: a small project. Approved approach: A (owner, 2026-12-02).

## Intent

The Trench Wars turf mode should show the same on-screen graphics the
Trench Wars zone showed through `cntrtimer.lvz` and the MERVBot trench
plugin: the MM:SS holding timer under the energy bar, the coloured
chevrons, the pre-round countdown and VICTORY / DEFEAT. More broadly, game
modes carry their own pictures (PNG files) that their rules switch on and
off, the way `.lvz` screen objects plus a server bot did. Lots of legacy
`.lvz` content will be imported, so `.lvz` files are read in and converted.

## Goals / non-goals

- Goal: a readable **picture pack** format of our own, a `.lvz` importer
  that writes it, and the turf rules driving the owner's pack exactly as the
  trench bot did.
- Goal: pixel placement identical to the `.lvz` (checked against the
  owner's screenshot: timer left edge at centre-68, 4 px under the gauge).
- Non-goal now: map (world) pictures — they go to the map editor's Extended
  Graphics later; the importer skips them with a note. No `.lvz` export.
- Non-goal now: the Game Mode Editor UI. Until it exists the trench mode
  ships with the owner's pack built in.
- Anti-goal: hard-coding the trench pictures in the client.

## Approaches considered

- **A. Own picture-pack format + `.lvz` importer** (chosen): readable,
  editable later, free of `.lvz` limits; a bit more work.
- B. `.lvz` as the native format: fastest for legacy, but binary, old
  limits, no own format.
- C. Hard-coded trench pictures (like the turret): fastest, a one-off.

## Design

**Pack** = a folder (later bundled in a crate) with PNGs and `pack.txt`:

```
# id  picture        anchor  x    y   frames  frame_time  layer  show_time
10000 0w.png         energy  -68  4   1       100         gauges 0
10500 victory_new.png energy -96  4   1       100         gauges 50
```

- `anchor`: the `.lvz` screen references (screen corner, `centre`
  (C), `energy` (E: below the energy bar), stats box, chat, …); x is
  measured from the screen centre for C, as in `.lvz`.
- `frames`: an animation strip split horizontally (the `.lvz` x-count);
  `frame_time` in 1/100 s for one cycle.
- `show_time` in 1/10 s: 0 = stays until turned off, else turns itself off.
- Pure black (0,0,0) is see-through, as in Continuum.
- Drawn at real pixel size in the HUD, not scaled with the world.

**Mode file** gets `graphics = <pack name>`. The mode's rules show and
hide object ids **per player** (chevron colour and victory/defeat differ by
team).

**Turf rules** (from MERVBot `graphics.cpp`/`spawn.cpp`, same ids):
- holding timer: ids 10000+d (minutes tens), 10010+d, 10020+d, 10030+d,
  colon 10060; shown each second while a team holds and no claim is
  pending; hidden at 0.
- countdown: 10040+d, 10050+d for the last 10 s before a round.
- chevrons: claim → red 10100 + 10103 (both sides); else yellow 10300 for
  the holding team, blue 10200 for everyone else; in the last 30 s they
  blink every 0.5 s.
- end of round: 10500 VICTORY to the winners, 10501 DEFEAT to the rest.

**Importer**: reads `CONT` sections, decompresses the `CLV1/CLV2` object
list, writes the PNG/BMP files and `pack.txt`; map objects are skipped.

## Left to the builder

Where packs live in the library; exact parsing of every `.lvz` anchor
letter; caching textures; tests (importer on `cntrtimer.lvz`, turf rules
emitting the right ids per player, placement maths).
