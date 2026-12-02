# Trench Wars Turf Zone, Crates, Attach, Keys, Commands — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A playable "Trench Wars test zone" (turf flag rounds, 8 bots per team) loaded from a zone crate, plus attach, every Continuum key and ? command, working doors (SVS too), and the "Team Full" roster view — one release.

**Architecture:** `sim` gains attach, doors and turf (static) flags, all deterministic integer simulation. A new crate `modes` (depends on `sim` only) runs game modes such as the Trench Wars turf rounds on the world's events. The client gains a building-block library (maps, ship settings, modes, bot sets) and the `.crate` zone format; the zone list shows Local Zones from crates. The `bots` crate gains a flag-room sector, door-aware paths, attach, and four zero-based basing behaviours.

**Tech Stack:** Rust workspace (`sim`, `bots`, new `modes`, `client` on macroquad), cargo test, GitHub Actions (Linux + Windows).

**Spec:** `docs/superpowers/specs/2026-12-02-trench-turf-zone-design.md`

## Global Constraints

- `sim` stays dependency-free, deterministic, integer maths, fixed 100 Hz tick; `modes` and `bots` depend only on `sim` and are deterministic too.
- Physics, attach, doors and flags match Continuum; never "improve". Every rule gets a test; record which source settled each "verify" in `docs/DESIGN.md`.
- Bots drive ships only through `sim::ship::Input`.
- Licences: zero (MIT) logic may be followed closely; ASSS (GPL-2.0-or-later) code may be used with its notice kept and listed in `THIRD_PARTY_NOTICES.md`; mervbot-trench/MERVBot: facts only.
- `assets/maps/trench.lvl` (from the owner's `trench (2025).lvl`) and `assets/ships/trench.conf` (from `SSCU-TW.conf`) go in the public repo (owner, 2026-12-02).
- Trench Wars default lineup: per team 5 Spiders, 2 Sharks, 1 Terrier, freqs 0 and 1; players join any team in any ship without replacing a bot.
- Doors work in SVS too (owner); otherwise the SVS crate uses the same pieces as v0.0.26.
- CI must pass `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` on Linux and Windows. Owner-facing text in plain language.

## Review Focus

1. F7 with nobody selected, yourself, an enemy, a non-Terrier with `TurretLimit=0`, or a full Terrier selected → Continuum's refusal message, nothing attaches, no panic (Task 2 test `attach_refusals`).
2. A crate naming a missing map/ship file/mode, or with a malformed line → listed in Local Zones with the reason, cannot be entered, game keeps running (Task 8 test `broken_crate_is_listed_with_reason`).
3. A door closing while a ship overlaps its tile → the ship is not trapped or killed; it behaves as Continuum (moves out under its own thrust) (Task 5 test `ship_inside_closing_door_can_leave`).
4. Flag touched while no round is playing, or the claimer dies/leaves before the 3 s claim completes → touch ignored / claim still decided only by touches, as mervbot-trench (Task 7 tests `touch_between_rounds_ignored`, `claimer_leaving_does_not_cancel_claim`).
5. An existing customised `zones/local-svs.txt` (lineup + admins) → preserved in the SVS crate on first start (Task 8 test `old_svs_zone_file_is_migrated`).

---

### Task 1: Roster view "Team Full"

**Files:**
- Modify: `crates/client/src/statbox.rs` (View, `next_view`, `lines`, header/columns)
- Test: in-module `#[cfg(test)]`

**Interfaces:**
- Produces: `View::TeamFull` (new `#[default]`), cycle `TeamFull → Names → Points → PointSort → TeamSort → Full → Frequency → Hidden → TeamFull`.

- [ ] **Step 1: Write failing tests** `team_full_is_default_and_first_in_cycle` (`Statbox::default().view == View::TeamFull`; after 7× `next_view` back to `TeamFull`; one `next_view` → `Names`), `team_full_rows_group_by_team_with_full_columns` (two freqs → heading rows "0000"/"0001" with counts like Team Sort, player rows carry squad, wins, losses, rating, average as Full does), `team_full_selection_skips_headings` (as the v0.0.22 roster test).
- [ ] **Step 2:** `cargo test -p client statbox` → FAIL (no `TeamFull`).
- [ ] **Step 3:** Implement: rows = Team Sort's grouping; each player row = Team Sort's left part + Full's `Squad W L R Ave` columns; header text as Full's ("Squad W L R Ave") after the count; width as Full.
- [ ] **Step 4:** Tests PASS; screenshot with `SSR_SCREENSHOT` in the SVS zone with bots.
- [ ] **Step 5:** Commit `Roster: Team Full view (default)`.

### Task 2: Attach in `sim`

**Files:**
- Modify: `crates/sim/src/ship.rs` (Input), `crates/sim/src/player.rs`, `crates/sim/src/world.rs` (step, kill, events)
- Create: `crates/sim/src/attach.rs`
- Test: `crates/sim/src/attach.rs` tests

**Interfaces:**
- Produces: `Input.attach: Option<u16>` (F7 pressed with that player selected; `Some(id)` while attached = detach), `Input.detach_turrets: bool`; `Player.attached_to: Option<u16>`; `World::turrets_of(carrier: u16) -> Vec<u16>`; events `Event::Attached { player: u16, carrier: u16 }`, `Event::Detached { player: u16 }`, `Event::AttachRefused { player: u16, reason: AttachRefusal }`; `pub enum AttachRefusal { NoTarget, NotTeammate, Unattachable, Full, LowBounty, LowEnergy, Carrying }` (only the variants Continuum actually checks — drop any that sources don't confirm).

- [ ] **Step 1: Failing tests** (Trench Wars settings via `Cfg::parse(include_str!("../../../assets/ships/trench.conf"))`, added in this task):
  - `attach_rides_with_carrier` — Spider (bounty ≥ 3, full energy) attaches to teammate Terrier; after 100 ticks of Terrier thrust, turret `x,y` == carrier's each tick; turret can rotate and fire; thrust input ignored.
  - `attach_refusals` — self, enemy, Spider target (`TurretLimit=0`), Terrier with 7 turrets, bounty 2 with `AttachBounty=3` → `AttachRefused` with the matching reason, `attached_to == None`.
  - `f7_again_detaches`, `detach_turrets_drops_all`, `carrier_death_detaches_all`.
  - `turret_penalties_slow_carrier` — Terrier with 2 turrets: top speed reduced by 2×`TurretSpeedPenalty`, thrust by 2×`TurretThrustPenalty` (units as nullspace-rs/zero apply them).
  - `attachable_ships_follow_turret_limit` — owner 2026-12-02: which ships can be attached to is the ship settings' `TurretLimit`, nothing else: SVS settings (`TurretLimit=5` every ship) → any teammate's ship; Trench Wars settings (`TurretLimit=0` except Terrier `7`) → Terrier only.
- [ ] **Step 2:** `cargo test -p sim attach` → FAIL.
- [ ] **Step 3:** Implement from nullspace-rs / zero (`Game::Attach`, turret update) cross-checked with ASSS `game.c` attach handling; energy/flag rules only as confirmed by two sources; record sources in DESIGN.md "Attach".
- [ ] **Step 4:** `cargo test -p sim` PASS (all old tests too).
- [ ] **Step 5:** Commit `sim: attach to teammates (turrets)`.

### Task 3: Every Continuum key works

**Files:**
- Modify: `crates/client/src/controls.rs`, `crates/client/src/options.rs` (only if the audit finds a missing default), `crates/client/src/main.rs`, `crates/client/src/game.rs`, `crates/client/src/statbox.rs` (selected player id)
- Test: in-module tests

**Interfaces:**
- Consumes: Task 2 `Input.attach`, `Input.detach_turrets`, events.
- Produces: `Statbox::selected_id(&self, players: &[RosterPlayer]) -> Option<u16>`; `RosterPlayer.id: u16`.

- [ ] **Step 1: Failing tests** `attach_key_uses_roster_selection` (Attach action pressed + selection id 5 → `Input.attach == Some(5)`), `detach_turrets_key_maps`, `spectate_key_toggles_spectator` (Game leaves play → `in_game == false`, again → re-enters by Continuum's rule), `graphics_key_does_what_continuum_does` (builder first confirms the Graphics action in Continuum; test that behaviour), `every_bindable_action_has_an_effect` (loop over `Action::ALL`: each maps to an input bit or a client action; none ignored).
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Implement; `AttachRefused` shows **nothing** to the player (owner 2026-12-02: silent; the event stays for bots/tests); audit `Action::ALL` against Continuum's key screen/F1 help (record any addition in DESIGN "Keys").
- [ ] **Step 4:** PASS; manual check in SVS: tick a Terrier bot (`?bot add` Terrier) → F7 attaches.
- [ ] **Step 5:** Commit `Keys: attach, detach turrets, spectate, graphics`.

### Task 4: Continuum ? commands

**Files:**
- Create: `crates/client/src/commands.rs` (registry + offline handlers)
- Modify: `crates/client/src/chat.rs` (`LOCAL_COMMANDS` → registry), `crates/client/src/main.rs` (`test_command` dispatch)
- Test: `commands.rs` tests

**Interfaces:**
- Produces: `pub enum CommandKind { Offline, NeedsOnline, Admin, Test }`; `pub fn kind(word: &str) -> Option<CommandKind>`; `pub const ALL: &[(&str, CommandKind, &str /*help*/)]` with exactly the spec's lists (Offline, NeedsOnline, Admin) plus existing test commands (`?bot ?kill ?shutdown ?sound ?prize ?players ?flags`).
- `NeedsOnline` reply text: "?WORD needs online play (coming with servers)."

- [ ] **Step 1: Failing tests** `every_spec_command_is_known` (each spec command → expected kind), `online_only_commands_answer_politely`, `lines_and_namelen_change_chat` (`?lines=12`, `?namelen=16` as Continuum's limits), `ignore_hides_a_player`, `get_and_set_need_admin_and_change_arena_value` (`?set Misc:BounceFactor:20` as admin → `world.arena.bounce_factor == 20`; non-admin refused), `help_lists_commands`. (`?arena`/`?go` are tested in Task 9.)
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Implement handlers (`?log` writes `session.log` next to the program; `?savemap` writes a BMP of the map; `?sound` keeps the existing sound-list behaviour when given a name, Continuum's volume setting when `=x`).
- [ ] **Step 4:** PASS.
- [ ] **Step 5:** Commit `Chat: Continuum ? commands`.

### Task 5: Doors

**Files:**
- Create: `crates/sim/src/doors.rs`
- Modify: `crates/sim/src/map.rs` (door solidity from state), `crates/sim/src/settings.rs` (`[Door]`), `crates/sim/src/world.rs`, `crates/client/src/main.rs` + `radar.rs` (draw open/closed), `crates/bots/src/brain.rs` (`MapCache` invalidation)
- Test: `doors.rs`, `bots` tests

**Interfaces:**
- Produces: `ArenaSettings.door_delay: i16`, `door_mode: i16`; `TileMap.doors_open: u8` (bit n = door tile 162+n open); `TileMap::is_solid` treats an open door as empty; `sim::doors::Doors { next_change: u32, rng: VieRng }` with `fn tick(&mut self, map: &mut TileMap, arena: &ArenaSettings, tick: u32) -> bool` (true when doors changed); `Event::DoorsChanged`; `MapCache::doors_changed(&mut self)`.

- [ ] **Step 1: Failing tests** `door_modes_match_continuum` (for `DoorMode` -2, -1, 0, 5, 255 and a fixed seed, the open bits over the first 10 changes equal the sequence zero/nullspace compute — copy expected values from running their algorithm by hand in the test comment), `doors_change_every_door_delay` (SVS `DoorDelay=400` → changes at 400-tick steps), `closed_door_blocks_open_door_lets_through` (ship and bullet), `ship_inside_closing_door_can_leave` (Review Focus 3; Continuum behaviour per sources), `bots_replan_when_doors_change`.
- [ ] **Step 2:** Run → FAIL.
- [ ] **Step 3:** Implement from zero `Map::UpdateDoors`/nullspace with the existing `sim::rng` door seed; parse `[Door]` from cfg (SVS values `DoorDelay=400`, `DoorMode=-1`; Trench Wars `250`, `6`).
- [ ] **Step 4:** `cargo test --workspace` PASS; screenshot SVS showing open doors.
- [ ] **Step 5:** Commit `sim: doors open and close (DoorDelay/DoorMode)`.

### Task 6: Turf flags (`FlagMode=2`, static flags)

**Files:**
- Modify: `crates/sim/src/flaggame.rs`, `crates/sim/src/world.rs` (event), `crates/client` flag drawing/radar if needed
- Test: `flaggame.rs` tests

**Interfaces:**
- Produces: with `max_flags == 0` and flag tiles on the map, `FlagGame.flags` = one `FlagState::OnMap { x, y, owner: None }` per flag tile, never carried; `Event::FlagClaimed { flag: usize, player: u16, team: u16 }` when a player of another team (or any team for an unowned flag) touches it; owner changes immediately.

- [ ] **Step 1: Failing tests** `trench_map_has_three_static_flags` ((510,269),(512,269),(514,269)), `touch_changes_owner_and_reports`, `own_team_touch_reports_nothing_new` (no event when owner unchanged), `static_flags_never_carried_or_dropped`, `carried_flag_game_unchanged` (an existing SVS flag test still passes untouched), `periodic_turf_reward` (Trench Wars `[Periodic] RewardDelay=15000`: owning teams' players get points every 150 s by ASSS's `[Periodic]` rule; parse the `[Periodic]` settings).
- [ ] **Step 2:** Run → FAIL. **Step 3:** Implement per ASSS `flagcore.c`/`fg_turf` (keep ASSS notice if code is used). **Step 4:** PASS. **Step 5:** Commit `sim: turf (static) flags`.

### Task 7: `modes` crate and the Trench Wars turf mode

**Files:**
- Create: `crates/modes/Cargo.toml`, `crates/modes/src/lib.rs`, `crates/modes/src/turf.rs`, `assets/modes/trench-turf.mode`, `assets/modes/none.mode`
- Modify: workspace `Cargo.toml`, `crates/sim/src/world.rs` (`World::send_to_spawn(id: u16)`)

**Interfaces:**
- Produces: `modes::Mode` enum `{ None, Turf(TurfRules) }`; `modes::parse(text: &str) -> Result<Mode, String>` (line errors "line N: ..."); `TurfRules { claim_delay: u32, hold: u32, end_show: u32, announce: u32, round_delay: u32, countdown: u32, warp_before_start: u32, warn_at: Vec<u32> }` in ticks, file values in seconds; defaults = Trench Wars (3, 90, 7, 10, 30, 10, 2, [30,10,1]); `modes::Runner::new(mode: Mode)`, `fn tick(&mut self, world: &mut World) -> Vec<Out>`; `enum Out { Message { text: String, sound: Option<u8> }, RoundWon { team: u16 } }`; `Runner::status(&self) -> String` (for `?flags`/HUD: holding team, seconds left). Mode files carry a `[Details]` section (free text lines, plain language) returned by `Mode::details(&self) -> Vec<String>`; `trench-turf.mode` describes claiming, the 90 s hold, rounds, and that only Terriers can be attached to (from the Trench Wars ship settings).

- [ ] **Step 1: Failing tests** (ticks driven against a small test map with one flag): `claim_completes_after_3s`, `holding_team_touch_cancels_claim`, `hold_90s_wins_round`, `hold_timer_pauses_while_claim_pending` (from the builder check), `warnings_at_30_10_1`, `round_cycle_end_announce_delay_countdown_warp` (players `send_to_spawn` 2 s before start), `touch_between_rounds_ignored`, `claimer_leaving_does_not_cancel_claim`, `mode_file_parses_and_reports_bad_lines`, `none_mode_does_nothing`.
- [ ] **Step 2:** Run `cargo test -p modes` → FAIL.
- [ ] **Step 3:** Implement from mervbot-trench facts (no code copied); messages in our own wording.
- [ ] **Step 4:** PASS. **Step 5:** Commit `modes: Trench Wars turf rounds`.

### Task 8: Library and `.crate` zone files

**Files:**
- Create: `crates/client/src/library.rs`, `crates/client/src/zonecrate.rs`, `assets/crates/svs.crate`, `assets/crates/trench.crate`, `assets/maps/trench.lvl`, `assets/ships/svs.conf` (copy of `testdata/svs/svs.cfg`), `assets/ships/trench.conf` (if not added in Task 2)
- Modify: `crates/client/src/bot_files.rs` (lineup/permissions now saved in the crate copy), `crates/bots/src/set.rs` (`builtin_sets` gains "TW base (16)")

**Interfaces:**
- Produces: `Library { maps: BTreeMap<String, Vec<u8>>, ships: BTreeMap<String, String>, modes: BTreeMap<String, String>, crates: BTreeMap<String, String> }`, `Library::load() -> (Library, Vec<String>)` (built-ins via `include_bytes!`, then `library/maps|ships|modes/` and `crates/` next to the program override by name); `ZoneCrate { name: String, map: String, ships: String, mode: String, bots: String /* bot set name */, lineup: Option<String> /* saved lineup text */, admins: Vec<String>, extra: Vec<(String, String)> }`; `zonecrate::parse(text) -> Result<ZoneCrate, String>`, `zonecrate::write(&ZoneCrate) -> String` (keeps `extra`, reserved keys `graphics`, `sounds`); `zonecrate::check(&ZoneCrate, &Library) -> Result<(), String>` (missing pieces, a turf mode on a map without flag tiles); `bot_files::save_crate(&ZoneCrate)` writes `crates/<file>.crate`.
- Crate text format (one `key = value` per line, `;` comments):
  ```
  name = Trench Wars test zone
  map = trench
  ships = trench
  mode = trench-turf
  bots = TW base (16)
  ```
- [ ] **Step 1: Failing tests** `builtin_library_has_svs_and_trench`, `crate_round_trips_and_keeps_unknown_keys`, `broken_crate_is_listed_with_reason` (Review Focus 2), `turf_mode_needs_flag_tiles`, `old_svs_zone_file_is_migrated` (Review Focus 5), `tw_base_set_is_5_spiders_2_sharks_1_terrier_per_team`.
- [ ] **Step 2:** Run → FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit `Library and zone crates`.

### Task 9: Local Zones in the zone list; entering a crate

**Files:**
- Modify: `crates/client/src/ui.rs` (`ZONES` const → crate list; "Local Zones" expandable group), `crates/client/src/game.rs` (`Game::from_crate`), `crates/client/src/main.rs` (`new_game`, zone entry, `?arena`/`?go`), `crates/client/src/zone_admin.rs` (acts on current crate), `crates/client/src/join.rs` (loading screen name)

**Interfaces:**
- Consumes: Task 8 `Library`, `ZoneCrate`, `check`; Task 7 `modes::Runner`.
- Produces: `Game::from_crate(c: &ZoneCrate, lib: &Library, kind: ShipKind, start: Option<(i64, i64)>) -> Result<Game, String>` (map, arena + ship settings from the crate's conf, `modes::Runner` in `Game.mode`, lineup); `Game.mode: modes::Runner`; mode `Out`s go to chat/sounds each frame; `MenuBar::set_zones(Vec<ZoneEntry>)` with `ZoneEntry { name: String, problem: Option<String> }`; the group line "Local Zones" opens/closes with Enter/click and Up/Down as the owner described.

- Also produces (owner 2026-12-02): a small **"Game mode details"** text button on the in-zone screen, in the menu-entry style, opening a window like F1 help with `Mode::details()` plus the zone's map/ship settings names; Esc or a click closes it. Test `game_mode_details_shows_mode_text`.
- [ ] **Step 1: Failing tests** `svs_crate_builds_the_same_world_as_before` (same map bytes, arena and ship settings equal to `ArenaSettings::svs()`/`ShipSettings::svs`, same lineup; with doors forced as v0.0.26 the world after 1000 ticks equals the old constructor's), `trench_crate_builds_trench_world` (arena `flags.flag_mode == 2`, three static flags, Terrier `turret_limit == 7`), `zone_list_shows_local_zones_group` (collapsed/expanded rows), `broken_crate_cannot_be_entered`, `arena_and_go_use_local_zones`.
- [ ] **Step 2:** Run → FAIL. **Step 3:** Implement. **Step 4:** PASS + screenshots: zone list expanded; Trench zone spawned. **Step 5:** Commit `Zone list: Local Zones from crates`.

### Task 10: Flag-room sector and door-aware, attach-capable bots

**Files:**
- Create: `crates/bots/src/sector.rs`
- Modify: `crates/bots/src/brain.rs` (`MapCache` keeps sectors), `crates/bots/src/nodes.rs` (attach/detach, go-to-sector, spread nodes), `crates/bots/src/runner.rs` (passes events: doors, flags)

**Interfaces:**
- Produces: `sector::FlagRoom { flag: (i64, i64), entrance: (i64, i64), tiles: Vec<(i64, i64)> }`; `sector::flag_room(map: &TileMap) -> Option<FlagRoom>` (zero `TrenchWars::BuildFlagroom` logic: average of 1 or 3 flag tiles, flood within door/corridor limits, entrance = flag + (0, 12)); `MapCache::flag_room(&mut self, map) -> Option<&FlagRoom>`; nodes `GoToFlagRoom`, `SpreadFromTeam { min_px: i64 }`, `AttachToTerrier`, `Detach`.

- [ ] **Step 1: Failing tests** on `assets/maps/trench.lvl`: `flag_room_found_on_trench_map` (flag (512,269), entrance (512,281), tile count within zero's bounds and containing the three flag tiles), `no_flag_room_on_svs_map_is_fine`, `bot_attaches_to_teammate_terrier_after_respawn`, `path_from_spawn_to_flag_room_exists_with_doors_open_or_closed_as_scheduled`.
- [ ] **Step 2:** Run → FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit `bots: flag-room sector, attach, door-aware paths`.

### Task 11: Basing behaviours (Spider, Shark, Terrier, Javelin)

**Files:**
- Create: `crates/bots/src/basing.rs` (trees), possibly `crates/bots/src/predict.rs` (bomb/bounce prediction)
- Modify: `crates/bots/src/behaviours.rs` (`Behaviour::{BaseSpider, BaseShark, BaseTerrier, BaseJavelin}`, names "Base Spider", "Base Shark", "Base Terrier", "Base Javelin", help lines), `crates/bots/src/set.rs` ("TW base (16)" uses them)

**Interfaces:**
- Consumes: Task 10 sector/nodes, Task 2 attach.
- Produces: the four behaviours selectable in Zone Admin, `?bot` and bot sets.

- [ ] **Step 1: Failing tests** (each on the Trench Wars map, deterministic seed): `base_spider_dodges_and_finishes_low_energy_rusher`, `base_shark_mines_entrance_and_flags_not_near_own_terrier`, `base_shark_repels_incoming_bomb`, `base_terrier_moves_to_safest_partition`, `base_javelin_predicts_bounce_explosion` (prediction hits a target box behind a wall as zero's `JavBehavior` would), `basing_bots_reach_flag_room` (16-bot TW lineup, a bot of each team in the flag room within 60 s game time), `full_turf_round_ends_with_a_winner` (with `modes::Runner`, ≤ 15 min game time), `bots_stay_within_cpu_budget` (one tick of 16 bots under the stage-1 budget measured the same way).
- [ ] **Step 2:** Run → FAIL. **Step 3:** Implement from zero `zones/trenchwars/basing/*` on our nodes. **Step 4:** PASS. **Step 5:** Commit `bots: Trench Wars basing behaviours`.

### Task 12: Docs, version, release

**Files:** `docs/DESIGN.md` (sections: Attach, Keys audit, Commands, Doors, Turf flags, Game modes, Library & crates, Local Zones, TW bots, owner decisions of 2026-12-02), `docs/PROGRESS.md`, `THIRD_PARTY_NOTICES.md` (ASSS if used; Trench Wars map/settings note), `README.md` (zones), `Cargo.toml` version `0.0.27`.

- [ ] **Step 1:** `cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test --workspace` → all PASS.
- [ ] **Step 2:** Screenshots: roster Team Full, Local Zones list, a Trench Wars round in progress, attached turret.
- [ ] **Step 3:** Final whole-branch review (fresh reviewer), fix Critical/Important with tests.
- [ ] **Step 4:** Commit, push, wait for CI (Linux + Windows), tell the owner it is ready to publish; after publishing, deliver to `Documents\subspace-eternal` copying `settings.cfg`, `zones/`, `crates/` forward.
