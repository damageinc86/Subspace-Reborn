# Zone Admin as a folding tree — design

Owner: damageinc86, 2026-12-03 (mock-up of the Settings window).

## Why

The Zone Admin is growing (arena welcome message, menu colours, ship
settings files, spawn spots, more bot kinds). The owner wants it
organised like a tree in Settings' left-hand list, each bot kind with its
own page and its own bot sets.

## Owner's decisions

- Left-hand list: `Zone Admin` (folder) > `General settings`, `Arena
  settings`, `Bot settings` (folder) > `Bots`, `Zero bots basing`, `Zero
  bot solo`, `Zero bot turret`. Both folders start open.
- A folder shows the roster's arrow shape, in our neon green (not red):
  pointing down when open, right when folded; a click on it folds or
  unfolds.
- The right-hand pane holds the chosen item's options "in the same
  fashion it currently does", less what became its own line in the list.
- Loading a set on a bot page replaces **only that page's bots**.
- General settings: later an arena welcome message, menu colours... Arena
  settings: later ship settings files (from the Hangar's Engineering
  Bay), ASSS arena settings such as team spawn spots. Both to be decided.

## Approach

Chosen: keep the one lineup; a bot's behaviour decides its page (family):
our own behaviours -> Bots, zero's Base Spider/Shark/Terrier/Javelin ->
Zero bots basing, Zero solo -> solo, Zero turret -> turret. Pages are
views of that lineup (as v0.0.32's pages). Rejected: a lineup per page
(several runners and saves to keep in step, no gain).

## Design (Claude's calls marked *)

- Tree state lives with the Settings window (`SettingsScreen`): the
  selected node and the two folders' open flags. The pane
  (`ZoneAdmin`) is told the page each frame.
- Keys (*): Tab / Shift+Tab step through every visible line of the list,
  Ctrl+Right opens and Ctrl+Left folds the current folder; the pane keeps
  Up/Down/Left/Right/Enter/Del. Mouse: click a line to choose it, its
  arrow to fold or unfold. Folding the folder holding the chosen line
  chooses the folder.
- Pages:
  - Zone Admin / General settings: the Arena row (zone name) and a
    "coming" note (welcome message, menu colours) (*).
  - Arena settings: a "coming" note (ship settings files, spawn spots) (*).
  - Bot settings: the players line (all bots), Teams, Keep arena at,
    Bring in, Enter at, `[Deploy all] [Recall all]`.
  - Bots / Zero bots basing / Zero bot solo / Zero bot turret: `Bot set
    < >` (sets with bots of this page), `[Load] [Add to current] [Save as
    set]`, (turret: Team freq), the page's players line, its bots,
    `[Deploy] [Recall] [Add bot] [Remove]` for its bots only. Behaviour
    column (Bots, basing) cycles within the page's behaviours.
  - A set shows on every page it has bots for; Load / Add take only that
    page's part. Save as set saves only the page's bots.
  - Add bot: Bots a Warbird pub fighter (as before); basing a Base Spider
    in a Spider (*); solo and turret as v0.0.32.
- Arrow: `spectate.bm2` frame 0's pixels, recoloured to the font's neon
  green (115, 255, 99) keeping their shading, turned a quarter for "open".

## Non-goals

- No General / Arena settings content yet beyond the zone name.
- Bot behaviour unchanged.
