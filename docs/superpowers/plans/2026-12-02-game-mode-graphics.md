# Game-mode screen graphics Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The Trench Wars turf mode shows the owner's timer, chevron, countdown and VICTORY/DEFEAT pictures under the energy bar exactly as the Trench Wars zone did, from a picture pack the mode names; `.lvz` files import into packs.

**Architecture:** `modes::pack` reads/writes the pack list (`pack.txt`); `modes::turf::Runner::screen_objects` says which object ids each viewer sees now (the MERVBot rules); the client imports `.lvz` (`lvz.rs`), keeps packs in the library, and draws the visible objects in the HUD layer (`hud_graphics.rs`).

**Tech Stack:** Rust workspace (`modes` depends only on `sim`; client uses macroquad, `image`, and `miniz_oxide` — already in `Cargo.lock` via `png`).

**Spec:** `docs/superpowers/specs/2026-12-02-game-mode-graphics-design.md`

## Global Constraints

- `sim` untouched; `modes` stays dependency-free apart from `sim`, deterministic, tick-based (100 ticks/s).
- Object ids, positions and times exactly as `cntrtimer.lvz` (decoded table in Task 2's test).
- Pure black (0,0,0) is see-through. Pictures drawn at their own size in HUD pixels (`view::ui_layer`).
- The `energy` anchor's origin is y = 23 HUD px (measured: digits top at y 27 = E+4 on the owner's Continuum screenshot); x origin for every centre-based anchor is `ui_w / 2` rounded down.
- Map objects (`.lvz` map flag) are skipped, counted in the import result.
- Owner-facing messages in plain language. Commits end with the session's attribution lines.

## Review Focus

- A `.lvz` with BMP pictures or several frames (x/y count > 1): import keeps the file and frame counts; draw splits frames correctly.
- A pack whose `pack.txt` names a missing picture: the zone still starts; the object is skipped and one chat notice names the file.
- The viewer is spectating or on a third frequency: sees blue chevrons and DEFEAT (MERV: anyone not on the holding team).
- A window narrower than the timer row (ui_w < 200): drawing must not panic (negative x is fine).
- A `library/packs/NAME.lvz` that is corrupt: library load reports "can't be read" and continues.

---

### Task 1: Pack format (`modes::pack`)

**Files:**
- Create: `crates/modes/src/pack.rs`
- Modify: `crates/modes/src/lib.rs` (add `pub mod pack;`)

**Interfaces:**
- Produces:
  ```rust
  pub enum Anchor { TopLeft, Centre, BottomRight, Stats, SpecialsTop, SpecialsBottom, Energy, Chat, Radar, RadarText, Weapons, WeaponsBottom }
  // lvz letters in order: (none)=TopLeft, C, B, S, G, F, E, T, R, O, W, V; text names:
  // topleft centre bottomright stats specials specialsbottom energy chat radar radartext weapons weaponsbottom
  pub struct ScreenObject { pub id: u16, pub picture: String, pub x_anchor: Anchor, pub x: i16, pub y_anchor: Anchor, pub y: i16, pub frames_x: u16, pub frames_y: u16, pub frame_time: u16 /*1/100 s per cycle*/, pub layer: u8, pub show_time: u16 /*1/10 s, 0 = until off*/ }
  pub struct Pack { pub objects: Vec<ScreenObject> }
  pub fn parse_pack(text: &str) -> Result<Pack, String>   // errors "line N: ..."
  pub fn write_pack(p: &Pack) -> String                   // round-trips
  impl Pack { pub fn pictures(&self) -> Vec<&str> }      // distinct, in order
  ```
- Line format (one object per line, `;` comments, header comment written by `write_pack`):
  `id picture x_anchor x y_anchor y frames_x frames_y frame_time layer show_time`
  e.g. `10000 0w.png centre -68 energy 4 1 1 100 5 0`

- [ ] **Step 1: Write failing tests** `pack_round_trips` (write→parse equals original for two objects incl. `victory_new.png ... 50`), `pack_errors_name_the_line` (`"10000 0w.png middle 0 energy 4 1 1 100 5 0"` → `Err("line 1: unknown anchor \"middle\"")`; 10 fields → `Err("line 1: expected 11 values")`).
- [ ] **Step 2:** `cargo test -p modes pack` → FAIL (module missing).
- [ ] **Step 3:** Implement `pack.rs` as above.
- [ ] **Step 4:** `cargo test -p modes pack` → PASS.
- [ ] **Step 5:** Commit `Picture pack format for game modes`.

### Task 2: `.lvz` importer and the built-in Trench pack

**Files:**
- Create: `crates/client/src/lvz.rs`; `assets/packs/trench/` (pack.txt + 26 PNGs, produced by the importer); `assets/packs/trench-source/cntrtimer.lvz` (owner's file, the test fixture)
- Modify: `crates/client/Cargo.toml` (`miniz_oxide` with the version `png` already pulls in), `crates/client/src/main.rs` (`mod lvz;`)

**Interfaces:**
- Consumes: `modes::pack::{Pack, ScreenObject, Anchor, write_pack}`
- Produces:
  ```rust
  pub struct Imported { pub pack: modes::pack::Pack, pub files: Vec<(String, Vec<u8>)>, pub map_objects_skipped: usize }
  pub fn import(bytes: &[u8]) -> Result<Imported, String>
  ```
- Format: `"CONT"`, u32 section count; each section `"CONT"`, u32 decompressed size, u32 file time, u32 compressed size, NUL-terminated name, zlib data. Empty name + time 0 = object list: `"CLV1"|"CLV2"`, u32 object count, u32 image count, objects (10 bytes each: u16 `map:1,id:15`; screen: u16 `x_anchor:4, x:12 signed`, u16 same for y; u8 image; u8 layer; u16 `time:12, mode:4`), then images (i16 x count, i16 y count, i16 frame time, NUL name). Map objects (map bit 1) are counted and skipped. Files referenced by no screen object are dropped.

- [ ] **Step 1: Write failing test** `imports_cntrtimer`: on the fixture, 89 objects; `map_objects_skipped == 0`; files are the 26 PNGs; spot checks: id 10000 → `0w.png centre -68 energy 4 1 1 100 5 0`; 10060 → `colonw.png` x −12; 10040 x −26; 10050 x +2; 10100 → `arrowlr.png` x −96; 10103 → `arrowrr.png` x +72; 10104 → `arrowalr.png` frames_x 2; 10200 `arrowlb.png` −96; 10300 `arrowly.png` −96; 10500 `victory_new.png` x −96 show_time 50; 10501 `defeat_new.png` x −81 show_time 50; 10503 `startingsoon.png` x −90 show_time 30. Also `import(b"junk")` → `Err` (no panic).
- [ ] **Step 2:** `cargo test -p client lvz` → FAIL.
- [ ] **Step 3:** Implement `import`.
- [ ] **Step 4:** Test PASS. Then generate `assets/packs/trench/` from the fixture (a `#[test] #[ignore] fn write_trench_pack()` that writes `pack.txt` + files), run it once, and add test `builtin_trench_pack_is_the_import` comparing the committed `pack.txt` with `write_pack(&import(fixture).pack)`.
- [ ] **Step 5:** Commit `Import .lvz screen pictures into packs; built-in Trench Wars pack`.

### Task 3: Packs in the library; modes name their pack

**Files:**
- Modify: `crates/modes/src/lib.rs` (`Mode.graphics: Option<String>`, key `graphics = NAME`), `assets/modes/trench-turf.mode` (`graphics = trench`), `crates/client/src/library.rs`, `crates/client/src/zonecrate.rs` (`check`)

**Interfaces:**
- Produces: `Library.packs: BTreeMap<String, PackFiles>` with `pub struct PackFiles { pub pack: modes::pack::Pack, pub files: BTreeMap<String, Vec<u8>> }`; `Library::pack(&self, name) -> Result<&PackFiles, String>`.
- Built-in `trench` from `assets/packs/trench/` (`include_bytes!` each file). User packs: `library/packs/NAME/pack.txt` + pictures, and `library/packs/NAME.lvz` (imported on load). Bad ones → message `"library/packs/NAME: can't be read (...)"`, load continues.
- `check`: a mode naming a missing pack → `Err("game mode \"trench-turf\" needs picture pack \"x\", which is missing")`.

- [ ] **Step 1: Failing tests**: modes `mode_file_parses...` expects `graphics == Some("trench")`; library test `packs_load_from_folders_and_lvz` (temp dir with `library/packs/a/pack.txt`+`p.png`, `library/packs/b.lvz` = fixture, `library/packs/c.lvz` = junk → both a and b present, one message mentioning `c`); zonecrate test for the missing-pack error.
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** `cargo test -p modes -p client` → PASS.
- [ ] **Step 5:** Commit `Game modes name a picture pack; packs live in the library`.

### Task 4: Which pictures each player sees (turf rules)

**Files:**
- Modify: `crates/modes/src/turf.rs`

**Interfaces:**
- Produces: `impl Runner { pub fn screen_objects(&self, viewer_team: u16) -> Vec<u16> }` (sorted ids).
- Rules (MERVBot `graphics.cpp`/`spawn.cpp`):
  - Timer while `playing` and `left > 0`: `10000 + left/60/10`, `10010 + left/60%10`, `10020 + left%60/10`, `10030 + left%60%10`, `10060` (shown frozen before the first claim and during claims, as the bot left it).
  - Countdown between rounds while the last `Out::Countdown(n)` is current (new field, cleared at round start): `10040 + n%60/10`, `10050 + n%60%10`.
  - Chevrons only while `playing`: claim under way → `10100`, `10103`; else holder `Some(h)`: `10300` if `viewer_team == h` else `10200`. When `left <= 30` and no claim, chevrons shown only while `sub < 50` (on, off each half second; on at 30).
  - After a win until the next round starts: `10500` if `viewer_team == winner` else `10501` (new field `winner: Option<u16>`; the client hides them after the pack's show_time).

- [ ] **Step 1: Failing tests** (reuse `setup`, `touch`, `run_secs` helpers in `turf.rs` tests): `timer_shows_hold_time` (round start → `[10000,10011,10023,10030,10060]` for 1:30, chevrons none); `chevrons_by_team_and_claim` (team 0 holds: viewer 0 sees 10300, viewer 1 sees 10200; team 1 touches → both see 10100+10103); `chevrons_blink_in_last_30_s` (left 30, sub 0..49 shown, 50..99 hidden); `countdown_digits` (between rounds at countdown 9 → 10040, 10059); `victory_and_defeat` (after win viewer winner sees 10500, other 10501; gone at round start).
- [ ] **Step 2:** `cargo test -p modes turf` → FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** PASS.
- [ ] **Step 5:** Commit `Turf rounds say which pictures each player sees`.

### Task 5: Drawing the pictures under the energy bar

**Files:**
- Create: `crates/client/src/hud_graphics.rs`
- Modify: `crates/client/src/game.rs` (keep `pack: Option<PackFiles>` from `from_crate`), `crates/client/src/main.rs` (create `HudGraphics` per game, draw right after `draw_energy`; skip the big yellow countdown number when the mode has a pack)

**Interfaces:**
- Produces:
  ```rust
  pub struct HudGraphics { /* textures by picture, on_since: BTreeMap<u16, u64> */ }
  impl HudGraphics {
      pub fn new(pack: &PackFiles) -> (Self, Vec<String>)            // notices for unreadable pictures
      pub fn update(&mut self, visible: &[u16], tick: u64)            // remembers when each id turned on
      pub fn draw(&self, tick: u64)                                   // HUD layer, ui_w()/ui_h()
  }
  pub fn anchor_origin(a: Anchor, ui_w: f32, ui_h: f32) -> (f32, f32) // Centre/Energy x = floor(ui_w/2); Energy y = 23; TopLeft (0,0); BottomRight (ui_w, ui_h); others: Centre-based placeholders, documented
  pub fn shown(on_since: u64, show_time: u16, tick: u64) -> bool      // show_time 0 → true; else tick - on_since < show_time*10
  pub fn frame(frames: u32, frame_time: u16, since: u64, tick: u64) -> u32
  ```
- Black → alpha 0 when decoding (via `image`), textures `FilterMode::Nearest`.

- [ ] **Step 1: Failing tests**: `anchor_origin(Energy, 1024., 768.) == (512., 23.)`, timer 10000 at x −68 → left edge 444; `shown(100, 50, 599)` true, `shown(100, 50, 600)` false, `shown(100, 0, 10_000)` true; `frame(2, 100, 0, 49) == 0`, `frame(2, 100, 0, 50) == 1`, `frame(2,100,0,100) == 0`.
- [ ] **Step 2:** `cargo test -p client hud_graphics` → FAIL.
- [ ] **Step 3:** Implement; wire into `main.rs` (`game.mode.screen_objects(game.player().frequency)` each frame).
- [ ] **Step 4:** All client tests PASS; `cargo clippy --workspace --all-targets` clean; screenshot check with `SSR_SHOT`-style dev run if available, else build a release and ask the owner.
- [ ] **Step 5:** Commit `Draw game-mode pictures under the energy bar`.

### Task 6: Docs and release

**Files:** `docs/DESIGN.md` (section "Game-mode pictures"), `docs/PROGRESS.md` (session log), `THIRD_PARTY_NOTICES.md` (Trench Wars timer art: owner's `cntrtimer.lvz`), `Cargo.toml` version `0.0.31`.

- [ ] **Step 1:** Write the docs; bump the version.
- [ ] **Step 2:** `cargo test --workspace` and clippy pass.
- [ ] **Step 3:** Commit and push to main; tell the owner to publish `v0.0.31`.
