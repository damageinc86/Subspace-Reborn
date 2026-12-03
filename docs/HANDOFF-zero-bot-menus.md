> **Done 2026-12-03 (v0.0.32)**: see DESIGN "Zero bot menus" and the end of
> `docs/PROGRESS.md`. Only item 4 (command walkthrough) is ongoing.

# Handoff: finishing the zero bot implementation (Zone Admin menus)

For the next session. Read `CLAUDE.md`, then `docs/DESIGN.md` (sections
"Zero bot port", "Game-mode pictures") and the end of `docs/PROGRESS.md`.
The owner (damageinc86) is not a programmer: plain language, click-by-click
steps. Builds reach him through GitHub releases (PROGRESS "Delivery
routine"). Last release: **v0.0.31** (tested by the owner: all good).

## Where things stand

- zero's Trench Wars bot is ported as exactly as allowed (MIT):
  `crates/bots/src/zero/`. Basing (`basing.rs`) plus `solo`, `team`,
  `turret` (`trench_other.rs`), run by `brain::ZeroBrain`.
- zero's chat commands work by private message (since v0.0.30, Zone
  Admin only, level 10; others level 0): `!behavior`/`!b` (solo, basing,
  team, turret, none), `!setfreq`/`!sf`, `!setship`, `!behaviors`,
  `!commands`, `!help`; `;` chains commands (`!b solo;sf 1`). Code:
  `zero/commands.rs`, `ZeroBrain::hear`, `runner::Runner::hear`, client
  `bots_hear` in `main.rs`.
- Deploying today: the Zone Admin section of Settings
  (`crates/client/src/zone_admin.rs`, keyboard only: Up/Down rows,
  Left/Right values, Enter, Del, Ctrl+S) edits the lineup
  (`bots::lineup`, bot sets `bots::set`). Behaviours offered there
  (`bots/src/behaviours.rs`): zero's four basing ones (Base Spider/Shark/
  Terrier/Javelin) and our older "Duelist" and "Turret", which are our own
  approximations, **not** zero's. zero's exact solo/team/turret are only
  reachable by `!behavior` after a bot is in the arena.

## What the owner asked for (2026-12-03, his words summarised)

1. **"Zero bot turret" entry in the Zone Admin menu**: a dedicated entry
   where the Zone Admin sets up a whole zero turret team: edit the roster's
   ship types, choose one frequency for the team, and deploy them all at
   once. The bots run zero's exact `turret` behaviour.
2. **"Zero bot solo" entry in the Zone Admin menu**: a dedicated entry
   where the Zone Admin edits each solo zero bot's ship and its own
   frequency (per bot), and chooses the deployment. The bots run zero's
   exact `solo` behaviour.
3. **Mouse clicks everywhere in the Zone Admin menu**: every entry,
   value and button clickable, like the game's other menus (see how
   `settings_screen.rs` / `ui.rs` use `view::ui_mouse()` and
   `is_mouse_button_pressed`).
4. Walk the owner through the private-message commands in the game.

Note on zero's own rules for these trees (check in `trench_other.rs`
and zero's source, `/home/claude/ref/zero` or the owner's
`reference\zero-master.zip`): zero's `solo` and `team` `OnInitialize` ask
for a Warbird and the bot's own frequency; the runner carries out ship
and frequency requests and writes them into the lineup. A menu that sets
other ships or a shared frequency must decide with the owner whether the
menu's choice or zero's request wins (ask him; do not guess). zero's
Bomber turret tree never fights (kept on purpose).

## Suggested start

Use the brainstorming skill with the owner first (he decides layout and
what "chosen deployment" means: e.g. all at once vs. one by one, where
they appear). Questions likely worth asking, one at a time:
- Should the two entries be separate pages of the Zone Admin section, or
  rows in the existing lineup with a "zero solo/turret" behaviour?
- For the turret team: how many bots, which ships by default, and where
  they appear (start positions, or on a Terrier)?
- Are the saved setups part of the zone crate's lineup (Ctrl+S), as today?

Then plan (writing-plans) and build test-first, as this session did.

## Practical notes

- GitHub GraphQL is blocked in these sessions: use REST `gh api`; push
  with `git -c push.negotiate=true push origin HEAD:main`.
- `.gitattributes` keeps `assets/packs/**` byte-exact (Windows CI).
- Client tests that need a window can't run headless; keep drawing-free
  logic in plain functions and test those (as `combat::explosion_look`).
- Screenshots: `SSR_SCREEN=game SSR_ZONE=1 SSR_WINDOW=1024x768
  SSR_SCREENSHOT=/tmp/x.png,FRAMES xvfb-run -a ...` (zone 1 = Trench Wars).
