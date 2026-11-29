# The Hangar ("Hangar 18") — design

Date: 2026-11-29. Owner: damageinc86. Status: approved by the owner (2026-11-29); viewpoint changed by the owner the same day (see "Changes after approval").

## Intent

The hangar is the game's home screen: where you start, and where you come
back to between games. It should feel like a place, not a menu: a busy
DOS-era pixel-art hangar, re-imagining the hangar room of *Raptor: Call of
the Shadows* with the feel of a Star Wars game's hangar, but unmistakably
SubSpace. It is also the doorway to the big future tools (the six
stations), so their places in the picture are settled now even though the
tools themselves come later.

This milestone finishes the hangar's look, menus and presentation **one
level deep**: you can reach every station and open its menu; the tools
behind the menu entries come in later milestones.

## Goals

1. A still hangar picture, seen from the back of the hangar looking out
   through big open doors onto a runway (owner chose sketch "A").
2. Every ship (the 8 classic ships plus the Nightwasp: 9) has its own
   parking spot along the runway. The ship you last flew lands in its own
   empty spot when you come back from a game; the others are already
   parked.
3. Pixel-art crew and robots working on the parked ships, flight ladders
   against some ships, and light animation (sparks, blinking lights, a
   robot rolling by, small movements of the crew).
4. A faint menu bar along the bottom with three buttons: **Zones**,
   **Local VS.** and **Options**, in the style of the in-game menu bar.
5. Six **stations** in the picture. Hovering one with the mouse, or
   stepping onto it with the arrow keys (one loop together with the menu
   bar buttons), shows its name. Choosing it (click, Enter, or gamepad
   button) opens its station menu.
6. Each station menu lists what that station will hold (below); every
   entry shows "coming soon" for now.

## Non-goals (this milestone)

- The tools behind the stations (editors, importers, records, crates,
  beacons, deployment). Each is its own future project.
- Networking: Local VS. shows the note "Will be for LAN play."
- Other players' ships in the hangar.

## Anti-goals (a failure even if it works)

- Any change to the ships' look other than angle and perspective.
- A hangar that looks like a modern flat UI or a generic sci-fi asset
  pack rather than DOS-era pixel art with SubSpace styling.
- Text so bright or large that it hides the picture: labels and the menu
  bar stay faint, like the in-game bar.
- Copying Raptor's art: it is inspiration only; all art is drawn new.

## Constraints

- Ship pictures come only from the original game graphics. Angled views:
  the original roll files `wbroll.bm2` (Warbird), `jvroll.bm2` (Javelin),
  `sproll.bm2` (Spider), `lvroll.bm2` (Leviathan), `teroll.bm2`
  (Terrier), `weroll.bm2` (Weasel), `nwroll.bm2` (Lancaster),
  `shroll.bm2` (Shark): 36 × 36 frames, 10 per row, 40 rows (400 views
  of the ship turning), in the original Continuum graphics (checked
  2026-11-29). The client handles them like `ships.bm2` today: a built-in
  copy, and the player's own files if present. The **Nightwasp** (our 9th
  ship) has no roll file: its spot uses its own top-down picture, squashed
  top to bottom for perspective (angle and perspective only; Claude's
  call, owner to confirm).
- Large renders (`lrg_*.jpg`, `SHIPS2.BMP` in the owner's `Images.zip`) are
  a guide for drawing ladders and crew at the right scale; they are not
  drawn into the picture.
- Art resolution 640 × 360, scaled by whole numbers (2× for 1280 × 720,
  3× for 1920 × 1080); other window sizes letterbox with black bars,
  nearest-neighbour scaling (no blur).
- Keys follow the existing menu bar: Left/Right arrows (and gamepad
  d-pad) move along the loop, Enter / gamepad A chooses, Esc goes back.
  Mouse hover and click also work.
- Faint menu bar and labels: same see-through dark buttons, faint neon
  highlight and centred labels as the in-game bar (v0.0.11 changes).
- `sim` is untouched (the hangar is client-only).

## Approaches considered

1. **One painted picture plus moving parts (chosen by the owner).** The
   hangar is drawn as layered pixel art (back wall, floor and runway,
   doors, foreground pieces, crew and robots), put together by the game
   with the parked ships taken from the original roll pictures and small
   sprite animations on top. Positions of ships, stations and animations
   live in a small text file, so moving things needs no code change. The
   owner can repaint any layer in Photoshop and the game uses it.
2. Build the hangar from map tiles. Matches SubSpace's tile look and is
   easy to rearrange, but a perspective room fights a square grid and
   looks stiff.
3. The owner paints the picture and Claude wires it up. Most control for
   the owner, but all the drawing falls on him before anything works.

## Decided

### The scene

- Viewpoint: standing at the back of the hangar, looking out through big
  open doors at the far end onto a runway and space beyond (stars, maybe
  a planet edge). The floor recedes toward the doors.
- The runway runs from the doors down the middle of the floor toward the
  viewer. Parking spots line both sides: 9 spots, each marked on the floor
  (painted outline and a number), the ship standing in it facing the
  runway.
- Ships are shown with the roll frame that best shows a ship resting on
  the floor seen from behind and above at an angle; farther spots are
  smaller (scaled down by whole steps or shown at 1× while near ones are
  2×), so the perspective holds.
- Crew and robots: pixel-art people (mechanics, a pilot) and robots
  (a welding arm, a rolling cart droid, a hovering drone). Ladders lean on
  some ships. Light animation: welding sparks, blinking panel lights, a
  cart rolling along a fixed path, a crew member waving a wrench, the
  door's warning lights.
- SubSpace styling: the colours and wall look of SubSpace's own tiles
  (dark blue-grey panels, purple-blue trim as in the tileset), green and
  blue lights, the green-tube look of the menu bar, signage in the game's
  fonts.

### Coming back from a game ("To Hangar")

- From play, Esc → To Hangar → Yes (already exists) now opens the hangar.
- The ship you were flying flies in through the doors along the runway
  and settles into its own empty spot (a few seconds; any key or click
  skips it). All other spots already have their ships parked.
- On first start of the program (no game played yet) the hangar opens
  with all 9 ships parked.

- Going to the hangar ends the current game; choosing a zone starts a
  new one (local only until the server milestone; Claude's call).
- No new sounds this milestone (Claude's call): the hangar is quiet
  except for the landing ship's engine, reusing the game's own sounds.

### Choosing a ship and leaving for a zone (owner, 2026-11-29)

- Parked ships are **mouse-only**: click one to pick it. Ships are not in
  the arrow-key loop. Until a ship is clicked, the picked ship is the one
  last flown (Warbird the first time), so keyboard and gamepad players
  still fly their last ship.
- The picked ship's outline flashes slowly a few times as a thin pixel
  line.
- A faint marking painted on the runway reads **SELECT SHIP WHEN READY**.
- The Zones list includes the **local test zone** (the SVS map used so far).
- Choosing a zone (double-click or Enter on the zone line): the picked
  ship rolls along the runway and flies out through the doors.
- Then the **join screen**, after Continuum's (as recreated in the C
  nullspace client, `Game::RenderJoin`, read for facts): black space with
  moving stars, the ship in the middle of the screen, and one line of blue
  text centred at 80 % of the screen height: "Connecting to server", then
  "Downloading level: N%" while the map downloads (only when there is one
  to download), then "Entering arena". Ours: the ship shown is the one you
  just watched leave, flying among the stars with its own engine trail;
  the stars streak past with a faint glowing trail (owner). For the local
  test zone the lines show briefly (map and settings "load" from disk) so
  the screen is seen for a moment, then the game starts in that ship.

### Starting

- The program now opens in the hangar instead of straight in a game
  (Claude's call, following DESIGN: the hangar is the home screen).

### Menu bar in the hangar

- **Zones**: the existing zone list; choosing the zone starts the game
  as today (the ship you last flew, Warbird the first time).
- **Local VS.**: a small panel with the note "Will be for LAN play."
- **Options**: opens the existing Settings window.

### The six stations and their menus

Each station is a place in the picture (a doorway, a workbench, a
console...) with a name sign. Its menu opens as a panel in the style of
the existing Settings window, listing its entries; choosing an entry
shows "coming soon".

1. **Workshop**: Ship settings editor; Bot editor; (later) Stellar
   Frontier ship setups.
2. **Map Making**: Map editor; Tileset editor; Pictures and objects
   (`.lvz`-style); Sectors.
3. **Engineering**: Ship set importer / builder; Sound pack importer /
   builder.
4. **Archive & Records**: Pilot records; Stats; Screenshots; Save recent
   gameplay (later).
5. **Storage Depot**: Crates (build a zone package: maps, bots and ship
   settings per arena).
6. **Deployment**: Live deployment (start a zone here and fly in);
   Export beacon (for a standalone server).

### Quitting

- In the hangar, Esc with nothing open asks "Quit game?" Yes / No (the
  in-game "Q = Quit Game" stays as it is). Esc with a panel open closes
  the panel. (Claude's call.)

### Navigation loop

One Left/Right loop through everything: the six stations in their
left-to-right order in the picture, then Zones, Local VS., Options, and
around again. The highlighted station shows its name sign brighter with
a faint neon outline; mouse hover highlights the same way.

## Left to the builder

- Exact placement of each station, ship spot and animation in the
  picture (kept in the hangar layout text file).
- Which roll frame and which scale each spot uses.
- The palette details within "SubSpace styling".
- How the hangar's art is produced (drawn in code as pixel art, saved as
  PNG layers under `assets/hangar/`), as long as each layer is a plain
  PNG the owner can repaint.
- Landing animation timing and path.

## Changes after approval (owner, 2026-11-29)

- **View into the hangar**, not out: the camera stands at the open mouth
  of the hangar looking in. Ships leave down the screen toward the viewer
  (and out past the bottom edge) and land by rolling up the runway.
- **Much more refined DOS pixel art**, Raptor's hangar as the main
  reference (plus two loose style references): the room is rendered as a
  small 3D scene and reduced to a DOS-style palette with ordered dithering
  (`tools/hangar-art/`).
- **Ships:** the owner allowed liberties for correct perspective. Each
  parked ship is its own original top-down picture facing the viewer,
  seen slightly from above (squashed), with a little body thickness and a
  floor shadow. The roll pictures are not used.
- The Nightwasp waits on a lift at the far end of the runway.
- **Top-down after all (owner, 2026-11-29, 07:31):** "for now, we can
  switch to a top-down view, since those are the primary ship assets we
  currently have." The hangar is seen from straight above, like the game:
  ships shown exactly as their original pictures, at 2x, nose toward the
  open mouth at the bottom, with a floor shadow; stations are rooms along
  the top wall; the Nightwasp's lift sits between them; the runway runs
  down the middle to the mouth. Art: a lit height map, dithered to the DOS
  palette (`tools/hangar-art/make_hangar.py`).
- **The owner's background picture (2026-11-29, 07:46):** "adapt the ship
  selection and station markers to this image ... the ship will now fly
  out of the bay doors of this image upward." Owner chose: ships parked
  around the SELECT SHIP box; the clicked one rolls onto the box (the old
  one rolls back); departure up through the bay doors; landing down onto
  the box, then the ship turns to face the bay. Stations mapped onto the
  picture: Workshop (louvred building, top left), Map Making (HANGAR 18
  office platform), Engineering (left control pod), Archive & Records
  (right control pod), Storage Depot (crates, right), Deployment (red
  launch wall, right).
