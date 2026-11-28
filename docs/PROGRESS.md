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

Done (branch `milestone-1`):
- Cargo workspace with crates `sim`, `net`, `server`, `client`, `directory`.
  Only `sim` has real code; the others are placeholders that build and run.
- `sim` crate: integer-only, dependency-free ship movement at 100 Hz:
  thrust (forward/backward), rotation (400 = 1 turn/s, 40 directions),
  speed cap on total speed, per-axis tile collision with
  `16 / Misc:BounceFactor` bounce, map edges solid, `Radius` 0 = 14.
  Internal units: micro-pixels and 1/1000 (px per 10 s), so every tick is an
  exact integer add (see `crates/sim/src/lib.rs`).
- 20 unit tests (units, thrust, speed cap, rotation, bounce, determinism,
  "never inside a wall" over long random flights).
- GitHub Actions: `ci.yml` (fmt, clippy, tests on Win/Mac/Linux) and
  `release.yml` (zips for Win/Mac/Linux attached to a Release on `v*` tags).

How the formulas were checked: against the classic `.cfg` unit definitions
and the open-source Continuum-compatible client `plushmonkey/zero`
(formulas only, no code copied). **Not yet checked against ASSS or real
Continuum recordings**; values marked placeholder in `settings.rs`.

Next:
- Verify `sim` against the owner's reference links (ASSS movement/collision,
  defaults for `Misc:BounceFactor` and ship settings); add reference tests.
- Milestone 2: `.lvl` loader, minimal client flying one ship, original graphics.

Open questions:
- Project licence (none chosen yet; the manifests leave it unset).
- Exact original rounding (Continuum is closed source); ideally compare
  against recorded position packets from a real client.
- Afterburner, doors, prizes, energy: deferred to Milestone 4.
