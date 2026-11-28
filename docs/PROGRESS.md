# Progress log

## 2026-11-28 — Session 1 (planning)

Done:
- Agreed on architecture, language (Rust), stats design, networking approach
  and graphics policy. All recorded in `docs/DESIGN.md`.
- Repository created and connected.

Next:
- Milestone 1: Cargo workspace, `sim` crate with ship movement/rotation/wall
  bounce tests, GitHub Actions release workflow.
- Collect reference material from the owner (ASSS, Reticulum, bot sources,
  `.cfg`/`.lvl`/graphics backups).

## 2026-11-28 — Session 2 (Milestone 1)

Done:
- Cargo workspace with crates `sim`, `net`, `server`, `client`, `directory`.
  Only `sim` has real code; the others are placeholders that build and run.
- `sim` crate, integer-only and dependency-free, matching `nullspace-rs`:
  - units: position 1/1000 px, velocity px per 10 s (= 1/1000 px per tick),
    facing 40 000 per turn (400 rotation = 1 turn/s), 40 directions;
  - tick order: move x, move y (with bounce), rotate, thrust, cap speed;
  - thrust = trunc(heading x thrust) per axis via a 13-digit integer sine
    table (verified identical to exact math for all directions and u16 values);
  - forward and backward thrust both apply (holding both cancels);
  - speed cap on vector length, each axis truncated, computed exactly;
  - bounce: leading-edge tile check, move undone, `v*16/BounceFactor`
    (truncating), 0 means 16; outside the map is solid; `Radius` 0 = 14.
- SVS defaults from ASSS `conf/svs`: Warbird and Javelin movement values,
  `Misc:BounceFactor=22`.
- 25 unit tests (units, thrust, truncation, speed cap, rotation, bounce,
  SVS bounce, determinism, "never inside a wall" over long random flights).
- GitHub Actions: `ci.yml` (fmt, clippy, tests on Win/Mac/Linux) and
  `release.yml` (zips for Win/Mac/Linux attached to a Release on `v*` tags).
- Reference links recorded in `docs/DESIGN.md`; Bitbucket ones unreachable.
- Reviewed the owner's subspace-continuum zips (SSCC/SSCB/SSCD) and
  dotproduct: no change to ship physics; notes on what each is good for
  later are in `docs/DESIGN.md`.
- Reviewed ASSS (owner's zip): confirms client-side physics and setting
  units; no physics change. Its SVS ship values conflict with the C# port's
  (noted in `docs/DESIGN.md` and `settings.rs`).
- Reviewed Stellar Frontier source (owner's zips) as future gameplay
  inspiration; summary in `docs/DESIGN.md` "Future gameplay ideas".
  Proprietary EULA: ideas only, nothing copied or stored.

Next:
- Owner: real `.cfg` backups, ideally from a standard SVS zone, to settle
  which default ship values are right (ASSS and its C# port disagree).
- Milestone 2: `.lvl` loader, minimal client flying one ship, original graphics.
- Add remaining SVS ships' settings when `.cfg` import lands.

Open questions:
- Project licence (none chosen yet; the manifests leave it unset).
- Exact original rounding is only confirmed against `nullspace-rs`, not a
  real Continuum client; compare against recorded position packets later.
- Afterburner, doors, prizes, energy, gravity: deferred to Milestone 4.
