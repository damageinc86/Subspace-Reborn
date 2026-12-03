# Zero bot menus (Zone Admin) — design

Owner: damageinc86, 2026-12-03. From `docs/HANDOFF-zero-bot-menus.md`.

## Why

The Zone Admin can only deploy zero's base bots from the menu; zero's
exact `solo` and `turret` behaviours are reachable only by typing
`!behavior`. The owner wants dedicated menu entries for them and to use
the whole Zone Admin section with the mouse.

## Owner's decisions

1. **Separate pages.** The Zone Admin section gets three pages: the
   existing lineup ("Bots"), "Zero bot solo" and "Zero bot turret".
2. **Solo: the menu wins.** A zero solo bot keeps the ship and frequency
   the menu gives it. zero's `SoloBehavior` asks for a Warbird and hops to
   a random private frequency when it shares one; both are left out for
   solo bots. The fighting is zero's exact solo (Warbird) tree.
3. **Turret: bombers shoot.** zero's `TurretBomberBehavior` (Javelin,
   Leviathan, Shark) never fights: its first branch is an empty sequence
   that always succeeds. Rewritten so these riders fire bullets and bombs
   when appropriate while riding a Terrier.
4. **Mouse clicks everywhere in Zone Admin.**
5. "Move forward, fine-tune later": the rest are Claude's calls (below).

## Approaches considered

- **A (chosen by the owner): separate pages, one lineup underneath.**
  The pages are views of the same lineup: a bot's behaviour decides the
  page it shows on. One runner, one Ctrl+S save, sets keep working.
- B: new rows in the existing bot list with "Zero solo/turret"
  behaviours only. No place for a team-wide frequency or a team deploy.
- C: separate lineups per page. Two runners/saves to keep in step; more
  code for no gain the owner asked for.

## Design (Claude's calls marked *)

- Two new behaviours in `bots::behaviours::Behaviour`: `ZeroSolo`
  ("Zero solo") and `ZeroTurret` ("Zero turret"), at the end of the
  list, saved and loaded by name like the others. Their brains are
  `ZeroBrain`s that start in zero's `solo` / `turret` (the base ones
  start in `basing`). `!behavior` still switches any zero bot.
- Solo, menu wins: `solo_initialize` no longer sets `request_ship`; the
  solo tree has no frequency-hop branch. (* applies to `!behavior solo`
  too: the menu/lineup is always what the bot keeps.) `!setship` /
  `!setfreq` still work: they are explicit orders.
- Bomber turret (`turret::bomber`): the empty branch goes. While
  attached and not in a safe zone:
  - bombs when zero's own bomb-path check (`BombRectCollideQuery`, the
    one zero's basing Javelin uses: walls and bounces included) says the
    bomb hits the nearest enemy;
  - otherwise bullets, aimed with bullet lead (as zero's gunner), when
    the bullet's line meets the enemy (* at any range: the bomber's own
    15-tile "bullets when close" rule fired bullets aimed for bombs).
  - faces the bomb aim point when the enemy is over 15 tiles away, the
    bullet aim point when closer (*).
  Gunner and carrier trees stay zero's exact code.
- Zone Admin pages (*):
  - A "Page" row at the top: `[ Bots ] [ Zero bot solo ] [ Zero bot
    turret ]`, Left/Right or click.
  - Bots page: as today (every bot, including zero solo/turret ones).
  - Zero bot solo: one row per solo bot (Ship, Freq, Skill, State), then
    buttons `[ Deploy solo ] [ Recall solo ] [ Add solo bot ] [ Remove ]`.
    A new solo bot flies a Warbird on the lowest free frequency 2-9
    (else auto). Deploy brings in every solo bot at the lineup's
    "Bring in" pace; other waiting bots stay out.
  - Zero bot turret: "Team freq" row (0-9; sets every turret bot's
    frequency), one row per turret bot (Ship, Skill, State), buttons
    `[ Deploy team ] [ Recall team ] [ Add turret ] [ Remove ]`. Default
    new team: a Terrier, Warbird, Spider and Javelin. Turret bots come in
    all at once (ignore the "Bring in" pace) so they can attach together.
  - Page deploy: un-holds that page's bots, holds the other bots that are
    still waiting (so they don't follow), turns "Deploy all" on.
  - Ctrl+S saves everything with the zone, as today.
- Mouse: a click on a row selects it; on a value's `<` / `>` changes it
  (on the value itself: next value); on a button presses it; on a bot's
  column selects that column. Mouse wheel scrolls the bot list. Drawing
  and clicking share one layout function so they can't drift apart.

## Non-goals

- No change to zero's base, team, gunner or carrier trees.
- No new spawn places ("Enter at" stays "Normal spawn").
- Players other than Zone Admin get no new commands.

## Tests

- Solo bot keeps a Shark and frequency 5 for 30 s, alone on 5 or not.
- Bomber turret riding a Terrier fires bullets and bombs at an enemy.
- Menu pages: rows, team freq, page deploy holds others, add defaults.
- Click hit-testing on the shared layout (no window needed).
