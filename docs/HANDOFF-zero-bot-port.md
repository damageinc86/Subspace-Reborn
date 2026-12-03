# Handoff: port plushmonkey's zero bots faithfully (Trench Wars first)

Written 2026-12-02 at the end of the session that shipped v0.0.27. Start
the new chat by reading `CLAUDE.md`, `docs/DESIGN.md` (sections "Trench
Wars test zone" and "Trench Wars bots") and this file.

## What the owner wants (his words, 2026-12-02)

> "the bots need to perform in EXACTLY the same way as the zero bots
> performed. these bots are stopping on walls, floating idle. their
> behaviors are not like they were with the zero bots in a continuum
> server."

He approved this plan: **stop approximating zero and translate it file by
file**, preserving its behaviours. Start a dedicated effort for the
Trench Wars bots. Whether SVS bots also move to zero's own SVS behaviours
was asked but not answered; ask him before switching SVS.

The owner is not a programmer: plain language, click-by-click steps, no
jargon in messages to him.

## Why the current bots fall short

The v0.0.27 bots (`crates/bots`) take zero's *ideas* but run them on this
project's own movement layer, which is the root of what the owner sees:

- **Movement is ours, not zero's.** Our `path.rs` (A* + smoothing),
  `nodes.rs::path_to` (waypoint dropping), `steer.rs` (turn/thrust, plus
  an "arrive" mode added late) replace zero's `path/Pathfinder.cpp`,
  `path/NodeProcessor.cpp`, `Steering.h`, `Actuator.cpp` and
  `behavior/nodes/MoveNode.h`. Ours sticks on walls and at the Trench Wars
  map's 2-tile gaps (ships of radius 14 px in 32 px gaps); late patches
  (keep "tight" gap points, velocity-matching arrive, drop a point only
  when the next is in clear view) are symptom fixes. A lone bot of every
  ship now reaches the flag room in tests, but it looks hesitant and
  idles.
- **Behaviours are paraphrased.** `crates/bots/src/basing.rs` rebuilds
  zero's `zones/trenchwars/basing/*` from our node set; zero's Terrier
  (920 lines) was cut down (no X-radar toggle, entrance rush, bad-region
  warp), Javelin aim wiggle left out, danger/dodge are our own
  (`incoming`, `dodge`), mines laid within 1.5 tiles not 0.5, Sharks and
  Terriers excluded from "best flag claimer" (zero doesn't do that).
- **Flag room** (`crates/bots/src/sector.rs`) follows zero's
  `BuildFlagroom`, but the owner's `trench.lvl` has no doors round the
  room, so a doorless bound was added (roof curve from the start, ±40
  tiles). Check this against zero's real behaviour on this map.

## The plan the owner approved

1. **Flying first (its own release).** Translate zero's movement stack:
   `path/Pathfinder.cpp`, `path/NodeProcessor.cpp` (+ `Node.h`,
   `Path.h`), `Steering.h`, `Actuator.cpp`, `behavior/nodes/MoveNode.h`,
   and what they need from `Math.h`, `game/Map.cpp` (`CanFit`,
   `CanOverlapTile`, `IsSolidEmptyDoors`, edge sets for a ship radius),
   `RegionRegistry`. Every bot uses it, so this alone should stop the
   wall-sticking and idling. The "keys" output must drive our `sim::Input`
   (forward/backward/left/right/afterburner, etc.).
2. **Thinking.** Translate zero's behaviour-tree framework and nodes
   (`behavior/*`, `behavior/nodes/*.h`: Aim, Attach, Blackboard, Flag,
   InputAction, Map, Math, Move, Player, Region, Ship, Target, Threat,
   Timer, Waypoint) and `HeuristicEnergyTracker`, then the Trench Wars
   files in full: `zones/trenchwars/TrenchWars.cpp/.h`,
   `zones/trenchwars/nodes/*`, `zones/trenchwars/basing/*` (Spider, Shark,
   Terrier, Javelin, BasingBehavior). Optionally later: TW `solo`, `team`,
   `turret` behaviours, and zero's SVS (`zones/svs/*`) if the owner says
   yes.
3. **Checking.** Tests per translated part against what the C++ does
   (hand-worked cases from the source), plus scenario tests on the real
   map: a lone bot of every ship from both team starts reaches the flag
   room; the 16-bot lineup reaches it; a full turf round is won; CPU stays
   under 2 ms per tick for 16 bots (release build).

## Decisions already taken (keep them)

- **Floats are allowed in `bots`** for this port (zero uses `float`); copy
  its maths so it behaves the same. Physics stays in `sim`: integer,
  deterministic, 100 Hz, dependency-free, untouched. `bots` still depends
  only on `sim`. Note this in DESIGN when done (earlier docs say bots are
  integer-only).
- **Licence:** zero is MIT (plushmonkey). The project is AGPL-3.0-or-later;
  copying and translating zero's code is fine. Keep zero's copyright and
  licence notice in `THIRD_PARTY_NOTICES.md` (it already names zero) and
  say in each translated file's header which zero file it comes from.
- **Lineup (owner):** per team 5 Spiders, 2 Sharks, 1 Terrier (bot set
  "TW base (16)", `crates/bots/src/set.rs`); players join in any ship
  without replacing a bot; Zone Admin can change it.
- **Attach (owner):** F7 on an unattachable ship is silent; attachability
  comes only from `TurretLimit` (SVS: all ships 5; TW: only Terrier, 7).
- Turf rules, crates, Local Zones, game mode files: done in v0.0.27, see
  DESIGN. Don't change them in this effort.

## Where things are

- zero source: cloned in the cloud workspace at `/home/claude/ref/zero`
  (from https://github.com/plushmonkey/zero, commit `b3858f8`, 2026-06-27).
  If the new chat's workspace lacks it, clone it again (same commit).
  Bot code is under `zero/` (`behavior/`, `path/`, `Steering.h`,
  `Actuator.cpp`, `zones/trenchwars/`). ~8,500 lines for movement + nodes
  + TW; another ~2,100 in `game/ShipController.cpp` (read for facts only
  where nodes ask the ship controller for things; our `sim` is the ship).
- The owner's other reference zips (ASSS, Gigamon's C# server, SSCB/C/D,
  dotproduct, mervbot-trench, maps, ship settings) are on his PC in
  `Documents\subspace-eternal\reference\` (see `CLAUDE.md`).
- Our code: `crates/bots/src/` (admin, basing, behaviours, brain, command,
  lineup, maths, nodes, path, perceive, reach, runner, sector, set, skill,
  steer, tree; ~6,400 lines) and `crates/bots/tests/` (`basing.rs`,
  `fights.rs`). The runner/lineup/admin/set/command parts (spawning bots,
  Zone Admin, bot editor files) are ours and should stay; the brain,
  movement and behaviour parts are what get replaced by the port.
- Map/settings: `assets/maps/trench.lvl`, `assets/ships/trench.conf`;
  zone crate `assets/crates/trench.crate`; mode `assets/modes/trench-turf.mode`.
- Screens for checking by eye: run the client with
  `SSR_SCREEN=game SSR_ZONE=1 SSR_SHIP=<n> SSR_WINDOW=1280x720
  SSR_SCREENSHOT=/tmp/x.png,<frames>` under `xvfb-run` (zone 1 = Trench
  Wars).

## Things to know

- Tests that drive a `Brain` by hand must reset `cache.searches = 0` each
  tick (the `Runner` does it), or path searches stop after two.
- `sim/bots/modes` build optimised in test builds (`Cargo.toml` profile),
  so the full turf round test runs in seconds.
- `sim::weapon::project_bomb` predicts a bomb's flight with the game's own
  code (bounces, BombThrust recoil); zero's Javelin `SimulateBomb` can use
  it.
- Reach/fit in this project puts ships on tile corners; zero uses its own
  `CanFit` with float positions. When porting zero's pathing, port its
  fit/edge rules rather than reusing `reach.rs`.
- Delivery routine: push to `main`, CI green (Linux + Windows), owner
  publishes a GitHub release (tag like `0.0.28`), then download the zip
  into `Documents\subspace-eternal\subspace-reborn-v0.0.N-windows-x86_64`
  and copy `settings.cfg`, `zones/`, `crates/` from the previous version
  folder. Bump `Cargo.toml` version before each release. The release
  workflow bakes the licensed art from the private repo
  `damageinc86/subspace-eternal-artwork-assets` (log line "Licensed art
  files to bake in: 65").

## Open items from v0.0.27 (deferred minors, not part of this port)

- `?recycle` resets the sim flags but not the turf mode runner.
- Periodic reward pays for flags touched between turf rounds.
- Doors all start closed until the first DoorDelay (zero seeds fixed
  DoorMode at once).
- Crate names are compared case-sensitively against lower-cased library
  names.
- `project_bomb`'s doc comment sits inside `make`'s doc comment
  (`sim/src/weapon.rs`).
- Countdown "1" lingers briefly after "Round started!".
- Already done after v0.0.27 (on `main`, not yet released): F2 roster back
  to Continuum's views, Team Sort first.
