# Trench Wars turf zone, crates, attach, keys and commands — design

Date: 2026-12-02. Owner: damageinc86. Status: draft for the owner's approval (owner answers of 2026-12-02 included).

## Intent and why

Single-player is the player's **testing ground**. The game carries a library
of every building block (maps, ship settings, game modes, bot behaviours,
later ship graphics sets) and the player combines them into **zones**: the
traditional way (Trench Wars map + Trench Wars ship settings + Trench Wars
turf rules) or new ways (SVS ships on the Trench Wars map with Trench Wars
turf rules). A combination is saved as a **zone crate**, our own file type;
a deployed crate appears under **Local Zones** in the zone list and can be
entered and played with bots.

This deliverable builds the first real use of that idea: a **Trench Wars
test zone** with a running **turf flag game** in the base's flag room and
**bots** for every basing role (from plushmonkey's zero Trench Wars bots),
plus the pieces it needs: **attaching** to a Terrier, every **Continuum
key** working, Continuum's **? commands**, **doors**, and a new default
**roster view**.

### The owner's longer-term picture (recorded so this work fits it)

- **Engineering → Crate Builder** (a new line in the Engineering menu):
  connect maps, game modes, bots, ship settings, ship graphics sets (made
  by the ship builder) and so on, then "Save new crate" / "Overwrite crate".
- **Storage Depot** lists saved crates; each line has **Deploy crate**.
- Deployed crates appear in an expandable **Local Zones** group in the zone
  list (opened/closed with the arrow keys), ready to enter.
- **Game Mode Editor:** game modes are files of rules and values that the
  editor changes; several maps can share one mode (many turf maps share
  "claim the flag, hold it").
- Later still: crates become server packages run by a server manager on a
  VPS (see DESIGN "Licence", AGPL decision).

## Goals (this deliverable, in this order, one release at the end)

1. **Roster view "Team Full"** (owner): Team Sort's grouping (frequency
   heading with its player count, players under it, as Continuum's Team
   Sort) with the Full view's columns to the right of it: **Squad, W, L,
   R, Ave**. It is the **default** view and part of the F2 cycle.
2. **Attach, every Continuum key, every Continuum command.**
   - Select a teammate in the roster (PgUp/PgDn), press **F7**: attach as a
     turret, by Continuum's rules (`AttachBounty`, `TurretLimit`, turret
     penalties, energy rules, F7 again to detach, the carrier's Detach
     turrets key, carrier death detaches). Bots can attach too.
   - Every action in Settings → Keys works (today Attach, Detach turrets,
     Spectate, Graphics do nothing). Check the list against Continuum's
     defaults once more; add any default key that is missing.
   - Continuum's player **? commands**, all recognised: the ones that make
     sense offline work; the ones that need a server (squads, password,
     billing, file transfer, zone hopping) answer "needs online play" so
     nothing has to be added later; owner commands (`?get`, `?set`,
     `?setlevel`, `?getsettings`, `?recycle`) map to Zone Admin where they
     can. List: see "Commands".
3. **Doors** open and close by the arena's `[Door]` settings (`DoorDelay`,
   `DoorMode`), exactly as Continuum does, using the existing door seed in
   `sim::rng`.
4. **Library, game modes and crates.**
   - **Turf flags** in the game's flag core (`FlagMode=2`): static flags
     from the map's flag tiles (`MaxFlags=0`), owned by the last team to
     touch them, as Continuum/ASSS.
   - The **Trench Wars turf rules** as the first **game mode file**,
     separate from the flag core (a rule set the zone switches on, as the
     real zone ran them in a bot plugin): see "Turf game mode".
   - **Library**: built-in maps (`svs`, `trench`), ship settings (`svs`,
     `trench` = the owner's `SSCU-TW.conf`), game modes (`none`/carried
     flags as today for SVS, `trench-turf`), bot sets.
   - **Crate format** and loading; the zone list's **Local Zones** group
     lists crates; two built-in crates: **"Local test zone (SVS)"** (today's
     zone, converted) and **"Trench Wars test zone"**.
5. **Trench Wars bots.** zero's basing behaviours, one per ship, rewritten
   in our `bots` crate: Javelin, Spider, Shark, Terrier (details below).
   **Default lineup of the Trench Wars zone (owner, 2026-12-02): two bot
   teams, each 5 Spiders, 2 Sharks and 1 Terrier** (standard Trench Wars
   basing teams). Players join either team in any ship the arena allows;
   they don't replace a bot. Zone Admin and `?bot` change the lineup as
   usual. The Javelin behaviour is built too but is not in the default.

## Non-goals (later deliverables)

- Crate Builder screen, Storage Depot crate list with Deploy, Game Mode
  Editor, ship builder/graphics sets (the crate format reserves their
  places).
- Networking, servers, real squads/billing.
- LVZ graphics (the Trench Wars bot's chevrons/end-of-round pictures): text
  messages and sounds only.
- Other zero zones (devastation, hyperspace, ...), turret/solo/team TW bots
  beyond the four basing ships, warzone flagging.

## Anti-goals (would make it a failure even if it works)

- Physics, attach, doors or flags that differ from Continuum. Match, never
  improve; back every rule with tests.
- Trench Wars rules baked into the flag core so every turf zone gets them.
- Pieces welded together: any map must work with any ship settings and any
  mode (a mode that needs map features, e.g. a flag room, says so and the
  zone list shows why a crate can't start).
- Breaking the SVS zone: after conversion to a crate it uses the same map,
  settings, flags, bots and saved lineup as v0.0.26. The one intended
  change is doors (owner 2026-12-02: doors work in SVS too, exactly as in
  Continuum — SVS has `DoorDelay=400`, `DoorMode=-1` and ~1,450 door
  tiles), so the SVS bots must handle opening/closing doors as well.
- Setup for players: zero technical knowledge; crates are made in-game
  later, hand-edited files are only a stop-gap.

## Constraints

- `sim` stays dependency-free, deterministic, integer, 100 Hz (CLAUDE.md).
  Turf ownership, attach and doors are simulation (they move ships and
  block shots); the turf **game mode** runs outside `sim`, on the sim's
  events and tick count, deterministic too.
- Licences (DESIGN "Licence"): zero is MIT — its logic may be followed
  closely; ASSS is GPL-2.0-or-later — its code may be used with notices
  kept; mervbot-trench and MERVBot have no licence — facts only.
- Map and settings files: `trench (2025).lvl` and `SSCU-TW.conf` come from
  the owner's reference folder (Trench Wars' own files). **Owner
  (2026-12-02): they go in the public repository** like the SVS map, so CI
  scenario tests run on the real map.
- Releases are Windows-only for now; CI tests Linux and Windows.

## Approaches considered (owner chose 1)

1. **Zone rules as a separate game mode on top of the flag core**
   (chosen). The flag core does turf ownership exactly as Continuum; the
   Trench Wars round rules are a game mode file the crate selects. Fits the
   Game Mode Editor and crates; the future server can load the same mode.
2. **Round rules inside the flag game.** Simpler now, but every turf zone
   would get Trench Wars rules and separating them later means unpicking.
3. (Not offered) a hard-coded Trench Wars zone like today's SVS zone: no
   path to crates.

Map knowledge: the bots find the flag room automatically from the map as
zero does (`TrenchWars::BuildFlagroom`), and the result is kept as a map
**sector** that the future map editor can show and adjust (my call, owner
did not object).

## Parts in detail

### Roster "Team Full" (`client::statbox`)

- New `View::TeamFull`, first in the F2 cycle and the default; the rest of
  the cycle unchanged (Names, Points, Point Sort, Team Sort, Full,
  Frequency, Hidden). Columns as the two screenshots the owner sent
  (2026-12-02): left part = Team Sort (frequency headings "0000" with
  player count, red; players; your own name highlighted), right part =
  Full's Squad, W, L, R, Ave. Selection (PgUp/PgDn) walks the shown rows
  and skips headings, as the v0.0.22 fix.
- Width follows the HUD rules of the other wide view (Full).

### Attach (`sim`, client keys, bots)

- Rules from Continuum as recorded by nullspace-rs/zero/ASSS (builder
  verifies each against at least two of them): target must be a teammate
  in a ship whose `TurretLimit` > 0 and not full; attacher needs bounty ≥
  its ship's `AttachBounty` and full energy (Continuum's rule — verify);
  not while carrying flags if Continuum forbids it (verify); a turret
  rides at the carrier's position, can turn and fire, cannot thrust; the
  carrier gets `TurretThrustPenalty`/`TurretSpeedPenalty` per turret;
  F7 again detaches; the carrier's **Detach turrets** key drops all; the
  carrier's death detaches all. Which ships take turrets is only the ship
  settings' `TurretLimit` (SVS: all 5; Trench Wars: Terrier 7, others 0).
  A refused attach is **silent** (owner 2026-12-02).
- **"Game mode details"** (owner 2026-12-02): a small text button in the
  zone opens a window like F1 help with the arena's mode rules and
  details, taken from the mode file's `[Details]` text.
- Trench Wars values (owner's conf): Terrier `TurretLimit=7`,
  `TurretSpeedPenalty=150`, `TurretThrustPenalty=1`; `AttachBounty` 3 for
  most ships, 20 for some — read from settings, not hard-coded.

### Keys

- Settings → Keys already holds Continuum's 35 bindable actions with
  Continuum's defaults; make the four dead ones work: **Attach** (F7),
  **Detach turrets**, **Spectate** (enter spectator mode / leave the game
  as Continuum's key does), **Graphics** (Continuum's graphics toggle —
  builder confirms what it does in Continuum and builds that).
- Audit against Continuum's own key list (Continuum's F1 help / key
  screen; e.g. F5 decoy, F6 Thor, F3 rocket in the old SubSpace layout —
  our list already follows Continuum's) and add any missing default.

### Commands (`client` chat)

Work offline: `?lines`, `?namelen`, `?ignore`, `?kill`, `?status`,
`?flags`, `?spec`, `?target`, `?away`, `?log`, `?logbuffer`, `?sound`,
`?enter`, `?leave`, `?nopubchat`, `?obscene`, `?time`, `?best`, `?crown`,
`?score`, `?team`, `?scorereset`, `?arena` (lists Local Zones), `?go`
(enter a Local Zone by name), `?savemap`, `?music`, `?sheep`, `?buy` (when
the arena has a shop), `?userid`, `?owner`, `?ping`/`?lag`/`?packetloss`
(local: zero), `?loadmacro`/`?savemacro`, `?help` (lists commands).
Need online play (recognised, polite answer): `?squad*`, `?password`,
`?find`, `?zone`, `?chat`, `?cheater`, `?usage`, `?getnews`, `?getfile`,
`?putfile`, `?message(s)`, `?login`, `?adduser`, `?changepassword`.
Owner/admin (Zone Admin permission): `?get X:Y`, `?set X:Y:Z` (this
session's arena settings), `?setlevel`, `?getsettings`, `?recycle`.
Existing commands (`?bot`, `?flags now`, ...) stay. Source of the list:
minegoboom.com/server/commands.html.

### Doors (`sim`)

- `[Door] DoorDelay`, `DoorMode` as Continuum/ASSS (`clientset`, door
  seed in `sim::rng`): doors (tiles 162-169) open/close on the shared
  schedule; closed doors are solid to ships and weapons, open ones are
  not; drawing follows. **Doors work in SVS too** (owner, option A): its
  bots' path data must follow open/closed doors (re-plan on door changes).

### Turf flags (`sim::flaggame`, `FlagMode=2`)

- `MaxFlags=0` with flag tiles on the map → one static flag per flag tile
  (the Trench Wars map has three side by side at (510,269), (512,269),
  (514,269)); not carried; touching one sets its owner to the toucher's
  team (event to the game mode); drawn blue/yellow as today; flaggers on
  radar per `FlaggerOnRadar`. Facts from ASSS `flagcore.c`, `fg_turf`,
  `doc/flagstuff.txt`. Periodic turf rewards (`[Periodic]`) as ASSS if the
  settings ask for them.

### Turf game mode ("trench-turf", a mode file)

Values (from mervbot-trench, facts only), all editable in the file:
- A touch by another team starts a **claim** that completes after
  `ClaimDelay` = 3 s unless the holding team touches back (cancelled).
- The round is won when one team keeps the flag for `HoldTime` = 90 s
  (timer restarts at 90 on each completed claim).
- After a win: `EndShow` 7 s, announcement 10 s, `RoundDelay` 30 s with a
  10 s countdown; all players warped to spawn 2 s before the start.
- Messages at ≤30, ≤10 and ≤1 s left ("Wow! NAME claimed flag with 10
  seconds left!" style, own wording), with sounds where the plugin used
  them (Continuum sound numbers).
- Touches ignored while no round is playing.
- Requires: at least one static flag. The three flag tiles count as one
  objective (the plugin's single flag owner).

### Library and crates

- Built-in library compiled in (like the hangar layout); files in folders
  next to the program add to it or override by name: `library/maps/*.lvl`,
  `library/ships/*.conf`, `library/modes/*.mode`, `bots/` (existing bot
  sets), `crates/*.crate`. Licensed art keeps the existing private-repo
  route.
- `.crate` = a small text file (our format; hand-editable for now):
  zone name, map, ship settings, game mode, bot lineup (today's
  `zones/local-svs.txt` content moves here, old file read once and
  migrated), and reserved keys for ship graphics set, sound pack, etc.
  Unknown keys kept on save (future editors).
- Zone list: a **Local Zones** group listing crates (built-in two); entering
  one loads its pieces; Zone Admin and `?bot` act on the current crate's
  lineup. A crate whose pieces are missing or incompatible is listed with
  the reason and cannot be entered.

### Trench Wars bots (`bots`)

From zero `zones/trenchwars` (MIT), rewritten on our behaviour trees,
integer maths, our perception rules:
- **Shared:** leave spawn → path into the base → flag room; spread from
  teammates on the way; attach to the team's Terrier after respawn when
  allowed; react to doors.
- **Javelin:** bomb prediction with bounces/explosions, aim wiggle.
- **Spider:** gun fighter, dodges, stops dodging to finish low-energy
  rushers.
- **Shark:** rush, mines at entrance and on the flags, repel when in
  danger, not near own Terrier, detach to lay mines.
- **Terrier:** flag-room partitions, moves to the safest, avoids predicted
  bomb explosions, stays alive as carrier.
- **Flag room sector:** computed from the map's flag tiles as zero does,
  stored as a map sector (data the map editor will show later).
- Lineup: 5 Spiders, 2 Sharks, 1 Terrier per team; players add to a team
  in any ship (above).

## Testing (all parts)

- Unit tests for every rule (attach rules, door schedule, turf ownership,
  each game-mode timer edge, command parsing, crate parsing/migration,
  roster rows).
- Scenario tests in `sim`/`bots` on the real Trench Wars map: bots reach the
  flag room within a time bound; a full turf round ends with a winner;
  attach rides with the carrier; the SVS crate loads the same pieces as
  v0.0.26 and, with doors held as they were, steps to the same world as
  before (doors are the only intended change). Turf rule note from the
  check: the 90 s hold countdown pauses while a claim is pending
  (mervbot-trench).
- Screenshots for the roster, Local Zones and a round in progress.

## Left to the builder

File layouts inside modules, exact on-screen wording of messages, the
order of the five steps' internal tasks, performance work (pathfinding on
the bigger map), which Continuum sources settle each "verify" above (record
the answer in DESIGN.md).
