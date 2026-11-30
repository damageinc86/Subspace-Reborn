# Bots, stage 1: dogfighting bots, bot sets and Zone Admin

Design agreed with the owner (damageinc86) on 2026-11-29. Read the bot
brief under "Milestones" in `docs/DESIGN.md` first.

## Why

The owner wants the game to be a full **single-player test bench**: ship
settings, maps and game modes tried out alone, with built-in bots to play
with and against. No legacy bot injection (MERVBot DLLs, ZeroBot, outside
scripts): all bot logic lives in the game and is chosen from menus.

This first stage is **open-space dogfighting**. Later stages add base,
safe-zone and flag behaviours (Trench Wars turf, the owner's new "warzone
flagging"); those need map sectors, so they will be built together with
the first map-editor tools (the hangar's Map Making station). Stage 1 must
be built so those later behaviours slot in without a rewrite.

## Goals

1. Bots that fight in open space on **any map**, in any of the eight
   ships, using three built-in behaviours: **Pub fighter**, **Duelist**,
   **Turret**.
2. A **skill** setting per bot: **Easy, Normal, Hard**.
3. The hangar **Workshop** holds a library of **bot sets** (e.g. "SVS pub
   (8)"), not tied to any zone.
4. In a zone, the zone admin uses a new **Zone Admin** section of the
   Settings window to load sets into an arena, add or remove single bots
   and control how they are dispersed.
5. **`?bot` chat commands** for quick changes during play.
6. A **permission model** that today means "the person who launched the
   zone", but can later be given to named players or opened to everyone
   per command.

## Non-goals (stage 1)

- Map sectors, bases, safe-zone tactics beyond "don't fire from safe",
  flag behaviours (bots ignore flags; the flag game's normal rules still
  apply to them, e.g. a bot that kills a flagger gets the flags).
- Editing behaviours themselves (the Workshop edits *sets* of bots that
  use the built-in behaviours; a behaviour editor comes later).
- Networking. Everything runs in the local test zone (`World` plays the
  server's part, as for the flag game).
- Scripting (Lua/Rhai).

## Anti-goals (would be a failure even if it works)

- **Any change to physics.** Bots drive ships only through `sim::Input`,
  exactly the keys a player has. No setting positions, energy or
  cooldowns directly; no extra powers.
- Non-deterministic bots. The same world and seeds must produce the same
  fight, tick for tick (tests depend on it).
- Bots that see what a player in their place could not (see
  "Perception").
- Easy and Normal bots that feel like aimbots. Hard may be very good, but
  must still miss sometimes and be beatable.
- Copying GPL or unlicensed code (ASSS, MERVBot). Licences as always:
  zero and nullspace are MIT and may be adapted; ASSS and MERVBot are read
  for facts only.

## Approaches considered

1. **Small decision trees (behaviour trees), like zero's. Chosen by the
   owner.** Each bot runs a tree of small checks and actions ("can I see
   the target?", "find a path", "the shot would hit, so fire"). New
   behaviours are new trees built from the same parts. This suits the
   future Workshop behaviour editor and later base/flag behaviours.
2. A fixed plan per role written straight into code (a state machine). Quicker to start;
   every new behaviour is new code, and hard to show in an editor.
3. A scripting language from day one. Most open, but much more work
   before anything flies, and slower per tick.

## What the references do (facts used)

- **zero, SVS Warbird** (`zones/svs/WarbirdBehavior.cpp`): path to the
  target when it isn't visible; otherwise aim with lead prediction and
  hover around a "territory" spot at a leash distance from the target;
  fire bullets only when the predicted bullet line crosses the target's
  bounding box (box grown a little), not from safe, and only above 30%
  energy; bomb when above 65% energy, within 10 tiles and the bomb line
  would hit; repel when incoming damage within repel range exceeds own
  energy; warp out via a laid portal when it can't repel; burst near
  walls; multifire on when far (over 15 tiles), off when near; antiwarp
  on above 75% energy; collect the nearest green when there is no target.
- **zero, Trench Wars solo** (`zones/trenchwars/solo/`): defensive first
  (warp if incoming damage within 4 tiles exceeds energy; dodge incoming
  shots with afterburner); afterburner to chase when the target is over
  35 tiles away; path when the target can't be reached in a straight
  line; rush in when own energy exceeds the target's; back off and dodge
  the target's line of fire when close (under 20 tiles) and below 65%
  energy; fire only above 90% energy and only when the shot would hit;
  turn sideways to dodge while recharging. (zero uses this one tree for
  every ship; the per-ship versions were never written.)
- **MERVBot core** (`host.cpp`, `hack.h` TriangulateFireAngle) and **ASSS
  `funky/autoturret.c`** (fireControl): stationary turrets that face the
  nearest enemy within half a screen and fire with lead prediction
  (relative position and relative velocity, solved as a quadratic).
- zero's region registry: connected open areas are found by flood fill,
  so bots don't chase targets they can't reach.

## How it is built

### A new crate: `bots`

- Depends only on `sim`. **No other dependencies**, integer math only,
  like `sim`, so it is deterministic and testable headless. (zero uses
  floats; we don't.)
- Each tick the game asks the `bots` crate for each bot's `Input`, reading the `World`
  without changing it, then calls `World::step` with every player's input
  (the human's included). Bots therefore run before the tick, see the
  state a player would see at that moment, and are subject to the same
  rules.
- Each bot has its own `VieRng` (seeded from the arena seed and the bot's
  id) for skill randomness, so runs repeat exactly.
- The same crate will later run inside the server (Milestone 3); nothing
  in it may depend on the client.

### Behaviour trees

- A small tree engine in our own code: Selector, Sequence, Parallel,
  Invert, "always succeed", plus a per-bot blackboard (named values such
  as `target`, `aim_point`, timers). Nodes return Success, Failure or
  Running.
- Built-in behaviours are trees assembled in Rust and registered by
  name: `pub_fighter`, `duelist`, `turret`. A bot-set file names the
  behaviour; the tree is built when the bot is created.
- Node parts needed for stage 1 (the builder may add or merge):
  - *Queries:* own ship state; energy percent above N; nearest enemy
    (reachable and visible, see Perception); distance under N; target in
    a straight line (no walls); in safe; weapon ready (cooldown); item
    count (repels, portals, bursts...); incoming damage (sum of enemy
    weapons that will reach the bot within N tiles).
  - *Movement:* path to point; seek; arrive; hover at leash distance; face
    point; dodge line of fire; afterburner on/off.
  - *Weapons:* compute aim point (lead); fire bullet/bomb if the shot
    would hit; repel; burst; warp; portal; multifire/antiwarp toggles.
  - *Misc:* timers; random chance (skill-based); nearest green.
- Later stages add region/sector nodes (in base, in flag room, at
  entrance) without changing the engine.

### Steering: turning wishes into keys

- Movement nodes produce a wish: "face this direction" and "move toward
  or away from this point". A steering step converts it into `Input`:
  rotate left/right toward the wanted heading in the ship's own rotation
  steps, thrust forward or backward, afterburner if asked and energy
  allows. Toggle keys (multifire, antiwarp...) and one-shot keys (repel,
  warp...) are pressed for one tick only, as `Input` requires.

### Pathfinding and map awareness

- A* over the tile grid with the ship's radius as clearance, integer
  costs, recomputed only when the target moves far or every N ticks
  (builder picks N; budget below).
- Connected areas by flood fill per ship radius, cached per map; targets
  in another area are ignored.
- Doors (which open and close) count as walls for planning; bricks are
  checked when following a path. (Builder's call; revisit with bases.)
- No map marking needed in stage 1.

### Aiming

- Lead prediction: solve for when a weapon fired now meets the target,
  using the weapon's speed plus the shooter's velocity (weapons inherit
  ship velocity, as in the original) and the target's velocity; integer
  square root. Turret, Pub fighter and Duelist all use it.
- Fire only if the predicted line passes through the target's box, grown
  by a small margin, before the weapon's lifetime ends, and not through a
  wall.

### Perception

Bots see what a player in their ship could see:

- Ships within the screen-sized area around the bot (use Continuum's
  1024x768 view as the reference, unless the game already has a standard
  view size), plus what the radar shows for that ship.
- Cloaked or stealthed enemies are hidden from a bot exactly as they would
  be from a player (X-radar reveals stealth as for players).
- Bots on the same team are friends; the human is an enemy unless on the
  same frequency.

### Skill levels

Skill changes how a bot reacts, never what the physics allows. Starting
values (the builder tunes them by playtesting and records the final
numbers in DESIGN):

| | Easy | Normal | Hard |
|---|---|---|---|
| Reaction delay (new target, incoming shot) | 60 ticks | 30 ticks | 10 ticks |
| Aim error (random, in rotation steps) | +/-3 | +/-1 | 0 to 1 |
| Dodges a shot it noticed | 30% | 60% | 90% |
| Uses repel/burst/portal/warp | no | yes | yes, earlier |

### The three behaviours

- **Pub fighter** (from zero's SVS Warbird): as summarised in the
  references above. With no enemy, collect the nearest green; with no
  green, roam between random reachable open tiles.
- **Duelist** (from zero's Trench Wars solo): as summarised above; picks
  the nearest enemy and stays on it.
- **Turret** (from MERVBot / autoturret facts): spawns normally, then
  stops and stays where it is; turns to the nearest enemy within half a screen, fires with lead.
  No thrust except to hold position. Good for target practice.

Every behaviour works in every ship (a ship without bombs simply never
bombs, etc.).

### Bots as players

- A bot is a normal `World` player (`add_player`), with a name, so it
  appears in the F2 list, on radar and with its name tag.
- **Removing a bot:** `World.players` is indexed by id, so removal must
  not shift ids. Add a "left the arena" state to `Player` (weapons
  cleared, flags dropped as on ship change, skipped by the simulation
  and drawing, slot reusable). The builder chooses the exact form.
- Bots respawn like players and keep their behaviour.

## Bot sets and the Workshop (hangar)

- A **bot set** is a named list of bots. Each bot has: name, ship, frequency
  (a number or `auto`), skill, behaviour.
- Saved as plain text files in a `bots` folder next to the program (like
  `settings.cfg`; one file per set, e.g. `bots/svs-pub-8.txt`). Built-in sets ship
  inside the program: **SVS pub (8)**, **1v1 duelist**, **Target
  practice** (Turrets). A user file with the same name replaces a built-in set.
- Example file (the builder may refine the format; it must stay readable
  and hand-editable):

  ```
  Name=SVS pub (8)
  Bot=Raptor, Warbird, 1, Hard, Pub fighter
  Bot=Moth, Weasel, auto, Normal, Pub fighter
  ```

- **Workshop station → Bot Editor** (see the mockup in the chat of
  2026-11-29; same green Settings-window style): left column lists the
  saved sets and "+ New set"; right side shows the chosen set's bots (Bot,
  Ship, Freq, Skill, Behaviour), each value changed with Enter/Left/Right;
  buttons Add bot, Copy, Remove; a help line describing the selected
  behaviour; Ctrl+S saves; Esc returns to the hangar. **No zone or arena
  appears here** (owner, 2026-11-29: sets are a library, not linked to
  zones).

## Zone Admin (in game)

- A new **last section, "Zone Admin"**, in the Settings window, after
  Macros. Shown only to zone admins, and only while in a zone (not in the
  hangar). Same look as the other sections (owner approved the mockup).
- Contents, top to bottom:
  - **Arena** `< svs (Local test zone) >` with "1 of 1" (cycles through the
    zone's arenas; one today).
  - **Bot set** `< SVS pub (8) >` with **Load** (replace the arena's bots
    with this set) and **Add to current**.
  - **Players** line: "You + 6 bots in play, 2 waiting".
  - The **bot list**: Bot, Ship, Freq, Skill, Behaviour, State (In play /
    Waiting). Each value can be changed on the selected bot; Del recalls
    it.
  - **Dispersal** (owner agreed this meaning):
    - *Teams:* Even out with players / All on one freq / Each on own freq
      / As the set says. `auto` frequencies are filled by this rule.
    - *Keep arena at:* N pilots (Off, or 1-32). Bots are brought in from
      Waiting or sent back to Waiting so humans + bots = N.
    - *Bring in:* All at once / One every 1-10 s.
    - *Enter at:* Normal spawn (the only choice in stage 1; map sectors
      add more later).
  - Buttons: **Deploy all**, **Recall all**, **Add bot**, **Remove**,
    **Save as set** (writes the current lineup to the Workshop library).
  - Help line for the selected row, and "Only zone admins see this
    section".
- **The zone remembers the lineup it last ran** (bots, dispersal) and
  starts with it next launch. Stored per zone next to the program; the
  later "crate" format (Storage Depot) will take it over. Changes made in
  play are kept for the session; Ctrl+S in Zone Admin makes them the
  zone's saved lineup.
- Arena team rules (`Team:MaxPerTeam` and similar) apply to bots as to
  players.

## Chat commands

Admin-only in stage 1. Names match on a unique start of the name, case
ignored. Replies appear in the chat like other command replies. `?help bot`
or `?bot` alone lists them.

| Command | Does |
|---|---|
| `?bot list` | Bots in this arena: name, ship, freq, skill, behaviour, state |
| `?bot sets` | Sets in the library |
| `?bot load <set>` / `?bot addset <set>` | As Load / Add to current |
| `?bot add [n] <ship> [freq f] [easy/normal/hard] [behaviour]` | Add bots (default: 1, freq auto, Normal, Pub fighter) |
| `?bot remove <name>` / `?bot recall all` | Recall one / all to Waiting |
| `?bot deploy all` | Bring every waiting bot in |
| `?bot ship <name or all> <ship>` | Change ship |
| `?bot freq <name or all> <f>` | Change frequency |
| `?bot skill <name or all> <level>` | Change skill |
| `?bot do <name or all> <behaviour>` | Change behaviour |
| `?bot keep <n or off>` | Keep arena at n pilots |
| `?bot teams <even/one/own/set>` | Teams rule |
| `?bot save [set name]` | Save lineup (to the zone, or as a set) |

## Permissions

- Each zone has a list of **admins**; the person who launches the zone is
  always one. In the local test zone that is the player.
- Each `?bot` command and the Zone Admin section has a **required level**:
  admin (default), named players, or everyone. Stage 1 builds the
  check and stores levels in the zone's saved settings, but offers no UI
  to change them (that comes with the server milestone).
- Non-admins don't see Zone Admin; a `?bot` command they may not use
  replies "Only zone admins can use ?bot."

## Performance budget

100 Hz leaves 10 ms per tick for everything. 32 bots must cost under
2 ms per tick on the owner's PC in release builds: spread path searches
over ticks, cache flood fills per map and radius.

## Tests (headless, in `bots`)

- Same seeds, same fight: two runs of a bot fight give identical worlds.
- A bot reaches a target through a maze; ignores unreachable targets.
- Aim: stationary and moving targets are hit by lead shots; Hard hits
  more often than Easy over many trials.
- Never fires from a safe tile; never fires through a wall it can see.
- Turret holds position.
- Bots use only `Input` (by design: the crate has no write access to `World`).
- A 2v2 bot fight on the SVS map produces kills and respawns over a few
  simulated minutes without panics.
- The cost of 32 bots per tick stays within budget (a test that reports timing).
- Bot-set files load, save and round-trip; bad lines are reported, not
  fatal.
- Permission checks for commands.

## Calls made by Claude (owner to check)

These were not decided by the owner; they are proposals he can change:

1. Bot code uses whole-number maths, like the physics (determinism).
2. Skill levels Easy/Normal/Hard and what they change (table above).
3. Three behaviours in stage 1: Pub fighter, Duelist, Turret.
4. Bots see only what a player in their ship could see.
5. Zone Admin's **Save as set** button, and the zone remembering its last
   lineup; changes in play last the session until Ctrl+S.
6. The permission model (admins list, per-command level) is built now
   but has no UI to change it until the server milestone.
7. The `?bot` command names and syntax.
8. Bots are **not marked** as bots in the F2 list or name tags (they look
   like players); their names come from the set.
9. "Keep arena at N" can only use bots in the arena's lineup; if there
   aren't enough, it fills what it can and says so in Zone Admin.
10. Leaving the zone (To Hangar) ends the bots with the zone.

## Left to the builder

- The exact tree node set and how trees are written in Rust.
- Path cache details, re-plan interval, A* costs.
- Exact skill numbers after playtesting (record them in DESIGN).
- The "left the arena" state's exact form in `sim`.
- Bot names for the built-in sets (keep them short; 12 letters show in F2).
- File format details for sets and the zone lineup, within the rules above.

## Delivery

As usual: push to `main`, CI green, the owner publishes `v0.0.N`, Claude
downloads it to the owner's PC. Update DESIGN (bot section, skill
numbers) and PROGRESS at the end.
