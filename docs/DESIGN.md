# Subspace Reborn — Design Document

Working title: **Subspace Reborn**. A ground-up re-programming of the classic
SubSpace / Continuum, with original physics kept identical, modern networking,
and zero-knowledge setup for players who want to host their own zone.

## Goals (in priority order)

1. **Physics identical to the original.** Same 100 Hz fixed tick
   (centiseconds), same integer math, same tile collisions, same ship-setting
   names and units as classic `.cfg` files (e.g. `Warbird:MaximumThrust`,
   speeds in the original units). Behaviour must be verifiable by automated
   tests against reference values.
2. **Modern, easy networking.** Hosting a zone must be as easy as a TF2 /
   Risk of Rain / Killer Queen Black lobby: click buttons, pick values, done.
   - *Listen server*: "Host Lobby" button in the client runs the server
     embedded in the same process.
   - *Dedicated server*: the same server code as a standalone headless binary
     for a VPS (e.g. vultr.com), with an optional web/GUI admin. One file to
     install, no config editing.
   - Discovery: join by IP, shareable join codes, LAN discovery, and an
     open-source directory/relay service that anyone can run (client can list
     several). No single party controls it.
   - NAT traversal: UPnP/NAT-PMP auto port-forward, UDP hole punching via the
     directory, relay fallback.
   - Transport: modern UDP (QUIC via `quinn`, or `renet`), encrypted.
3. **Live editors and wizards (Reticulum-style).** Live ship-settings editor
   that broadcasts changes to connected clients; zone-setup wizard;
   game-mode wizards with every option exposed as UI (sliders, checkboxes,
   value fields such as round time). No manual config file editing ever.
4. **Built-in bots and game modes.** No DLL injection (MervBot/ZeroBot era is
   over). Common modes (CTF, deathmatch, KOTH, jackpot, flag games, base) are
   built-in modules configured by wizard. Custom logic via a sandboxed
   scripting language (Lua via `mlua` or Rhai) dropped into a folder.
5. **Graphics.** Use the original graphics. Ship-pack selector in the client
   (as players did back in the day). A zone can select a special ship pack in
   the setup wizard ("Browse for ship pack"); joining players download it
   automatically (like old `.lvz` downloads). Rights: the user has confirmed
   there are no rightsholder issues (other "Subspace ..." clones exist and the
   original reverse-engineered client is on Steam).
6. **Legacy import.** Import existing `.cfg` ship settings and `.lvl` maps.

## Stats: no central billing server

Replaces the SSC billing server. Stats (credits, kills, deaths, usage time,
MVP honors, per-zone everything) are kept by **both** the zone server and the
player's own machine, reconciled by handshake.

Design: **signatures, not just encryption** (a key shipped inside the client
can always be extracted, so encryption alone cannot stop tampering).

- Every player and every zone has an Ed25519 keypair. The player key is the
  player's identity (replaces billing username/password; names are bound to
  keys per zone, trust-on-first-use).
- At round end / periodically, the zone signs a stat *receipt*. Both sides
  store it. The local file may additionally be encrypted for privacy.
- On login, zone and player compare ledgers. A player cannot forge zone
  signatures; a zone cannot silently erase history the player can prove.
- Known limitation: anyone can run a zone that signs fake stats, so stats are
  as trustworthy as the issuing zone. Client shows per-zone stats and supports
  a "trusted zones" list.

## Technology

All Rust, one Cargo workspace.

| Crate | Purpose |
| --- | --- |
| `sim` | Deterministic physics/gameplay simulation. **No dependencies**, no rendering. Movement, rotation, tile collisions, bullets, bombs, mines, repels, bricks, prizes. Heavily unit-tested. |
| `net` | Protocol, packets, reliability, encryption. |
| `server` | Zones, arenas, game modes, bots, stats ledger. Embeddable + standalone binary. |
| `client` | Game client (Bevy or macroquad) with egui for editors, wizards, lobby browser, ship-pack manager. |
| `directory` | Small optional lobby directory / relay service. |

Why Rust (not Godot): Claude works in text/code and cannot operate the Godot
editor; a dependency-free deterministic `sim` crate can be tested headlessly;
the server cross-compiles to a single small Linux binary for VPS hosting.

## Releases

GitHub Actions builds Windows, macOS and Linux binaries when a `v*` tag is
pushed and attaches them to a GitHub Release.

## Milestones

1. Workspace skeleton, this doc, `sim` crate (ship movement, rotation, wall
   bounce at 100 Hz) with tests, release workflow.
2. Minimal client: load a `.lvl` map, fly one ship locally, original graphics.
3. Server + netcode; "Host Lobby" listen server; join by IP/code.
4. Weapons and full gameplay parity.
5. Stats ledger (signed receipts, reconciliation).
6. Live ship-settings editor, zone wizard, game-mode wizards, ship packs.
7. Built-in game modes, bot scripting, standalone server + admin UI, directory service.
8. Legacy `.cfg` / `.lvl` import polish.

## Reference material

Links supplied by the owner (2026-11-28):

- ASSS: https://bitbucket.org/jowie/asss/src/master/
- nullspace-rs (Rust client, integer physics): https://github.com/plushmonkey/nullspace-rs
- zero (C++ client/bot): https://github.com/plushmonkey/zero
- subspace-continuum: https://bitbucket.org/roxxkatt/subspace-continuum/src/master/

Bitbucket refuses automated access from Claude's workspace, so the two
Bitbucket repos could not be read. ASSS settings were read instead from the
GitHub ASSS port https://github.com/gigamon-dev/subspaceserver (C#, includes
the ASSS `conf/svs` files).

**Physics reference decision:** Continuum is client-authoritative (the server
does not simulate ships), so the closest available reference for ship
physics is `nullspace-rs`, which uses the original integer units. `sim`
follows it exactly: tick order (move, then rotate, thrust, cap speed),
integer velocity in pixels per 10 s, truncation rules, and wall bounce.
Where `zero` (older, floating point) disagrees, `nullspace-rs` wins.
Reference code is read for formulas only; nothing is copied.

Also reviewed (2026-11-28, session 2):

- **subspace-continuum** (owner attached zips of the Bitbucket repo): three
  unfinished C projects in ASSS style. Not stored in this repo.
  - *SSCC* (client): no ship movement (sends a fixed position). Its
    `physics.c` is an unused, incomplete weapon tracker (references an
    undefined `sintab`). Useful later: packet layouts (`packets.h`) for
    Milestone 3; weapon wall rule for Milestone 4 (per tick: move y then x;
    on a solid tile snap to the tile edge and reverse that axis, no bounce
    factor) — cross-check against nullspace-rs `weapon_simulation.rs`
    before trusting it; two sample maps (`distension.lvl`, `smallmap.lvl`)
    as test input for the Milestone 2 map loader. Its `graphics/` are test
    images, not the original art.
  - *SSCB* (biller): accounts, scores, squads, bans, chats. Ideas for the
    Milestone 5 stats ledger and name/identity handling.
  - *SSCD* (directory server): zone listing protocol, for Milestone 7.
- **dotproduct** (https://github.com/sharvil/dotproduct, TypeScript, 2017):
  a browser SubSpace-like game with its own server. Floating point, smooth
  (not 40-step) rotation, snaps the ship to the wall edge on a bounce, and
  thrusts before moving. It agrees on the big picture (x then y, both axes
  scaled on bounce, speed cap on total speed) but is not used as a physics
  reference. Possibly useful for UI/web ideas.

- **ASSS** (owner attached a zip of jowie/asss, 2026-11-28; GPL, so read
  for facts only, never copied). Confirms that the server does not simulate
  ship movement: it relays client positions, with speed sent as a whole
  number (`i16`, pixels per 10 s), consistent with `sim`. Setting units
  confirmed from `clientset.def` (400 rotation = 1 turn/s; `Radius` default
  14; `BounceFactor` 16 = no speed loss). Its `dist/conf/svs` gives all eight
  ships one identical movement template, while the C# port's `conf/svs` has
  per-ship values (and differs in ~30 other settings). Neither is proven to
  be the real SVS zone's settings; `sim` defaults use the C# port's per-ship
  values for now, and real `.cfg` backups from the owner should settle it.
  Useful later: `core/balls.c` (server-side powerball movement, Milestone 4),
  `packets/` (Milestone 3), `funky/autoturret.c` (bots, Milestone 7).

Still wanted from the owner:

- Recordings or logs from a real Continuum client (to confirm rounding)
- Subspace Reticulum code, MervBot / other bot sources
- Backups of `.cfg` ship settings (especially a real SVS zone's), `.lvl` maps, graphics
- Target platforms besides Windows

## Environment notes

- The first chat (2026-11-28) could not download crates (network setting was
  off). The user has since enabled "Use the internet while making files";
  new chats should be able to reach crates.io.
