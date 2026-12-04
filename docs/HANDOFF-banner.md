# Hand-off: banners (and a turret graphic fix)

For the next session. Written 2026-12-03 at the end of the v0.0.37 session.
Start by reading `CLAUDE.md`, then `docs/DESIGN.md` (newest sections are
near the end: "Zone Admin tree and spectators", "Taller Settings ...",
"Spectator lines ...", "Game screen settings, respawn countdown"), then the
end of `docs/PROGRESS.md`.

## Where things stand

- Latest release: **0.0.37** (the owner tagged it `0.0.37`, without the
  `v`; ask for `v0.0.38` next time). Installed on the owner's PC in
  `Documents\subspace-eternal\subspace-reborn-v0.0.37-windows-x86_64`
  (settings, zones and crates copied over from the previous version, as
  every release).
- The owner's PC folder holds builds and `reference\`, not the source:
  the source is the GitHub repo `damageinc86/subspace-eternal` (attach it,
  clone, work, push to `main`; the owner publishes the release, then
  Claude downloads it into his folder; see "Delivery routine" in
  `docs/PROGRESS.md`).
- `reference\Continuum40-analysis\` on the owner's PC: radare2 output of
  the owner's de-obfuscated Continuum 0.40 client (`strings.txt`,
  `functions.txt`, `disasm.txt`, `pseudo.c`, `NOTES.md`). Facts only, no
  copying its code (no licence). Ghidra's download is blocked in Claude's
  workspace; radare2 (apt) and angr (pip) work.
- Owner's standing rule (in `CLAUDE.md`): when you notice a
  SubSpace/Continuum behaviour our build lacks, ask in his exact wording
  and wait.

## The project: banners

Continuum's Esc menu has **B = Set Banner**; the owner kept it (he crossed
out Help ticker, Engine sounds, Arena List and the ship list) and agreed
it is its own project. Settings > Game screen was built without a Banner
line on purpose: add it there (owner chose to move Esc-menu items into
Settings > Game screen).

Facts found so far (verify and extend before designing):

- Continuum client strings (`reference\Continuum40-analysis\strings.txt`):
  "Must be in spectator mode to set your banner." (0x4acfd4), "Remove
  banner" (0x4ad098), a `banners` folder and `banners\*.bmp` (0x4ad0a8,
  0x4ad0b0): banners are picked from BMP files in a `banners` folder, only
  while spectating.
- A SubSpace banner is a small 12 x 8 picture (check the exact size and
  colour format in the references: nullspace below, ASSS's banner packet).
- nullspace (`reference\nullspace-master.zip`): `src/null/BannerPool.cpp`
  / `.h` (how banners are stored and drawn), `StatBox.cpp` (banners in the
  F2 roster), `PlayerManager.cpp` (banners by players' names / on ships?),
  `net/Protocol.h` and `net/Connection.cpp` (the banner packet).
- ASSS (`reference\grelminar-ASSS.zip`): `src/core/billing.c`,
  `billing_ssc.c` mention banners (stored by the billing server); also
  look for the banner packet in `src/include/packets/`.

Questions for the owner (one at a time, brainstorming skill):

- Where banners show: next to names in the F2 roster, beside the name tag
  under ships, both (check what Continuum does first and say so in his
  rule's wording if we lack it).
- How he wants to make one: pick a .bmp from a `banners` folder as
  Continuum does, and/or a small drawing grid in Settings.
- Whether bots get banners (e.g. per bot in the Zone Admin / Workshop).

## Also: a turret graphic design issue

The owner has "one design element issue with the turret graphic" and
wants it rolled into this project. **He has not described it yet: ask him
first.** Where turrets are drawn now:

- `crates/client/src/main.rs` `draw_turrets` (riders drawn as turrets on
  their carrier; `draw_others` skips riders).
- `crates/client/src/art.rs` `Effect::Turret` (`turret.bm2`, 40 x 40);
  Continuum also has `turret2.bm2` (client strings 0x4ae2b0 / 0x4ae2bc):
  check whether we use it.

## Open items (not this project)

- The owner once saw his "Solo" zero solo bot explode right after
  respawning while spectating it (v0.0.35). Not reproduced; owner: leave
  it for now.
- Arena settings: ship settings files from the Engineering Bay are still
  to come there (owner's plan); General settings: arena welcome message,
  menu colours.
