# Subspace Reborn — instructions for Claude

Read `docs/DESIGN.md` first: it records every decision made with the project
owner (damageinc86). Keep it up to date when decisions change.

- The owner is not a programmer. Explain things in plain language, give
  click-by-click steps for anything they must do, and keep setup for end users
  at zero technical knowledge.
- Top priority: physics identical to the original SubSpace/Continuum. Never
  "improve" physics; match it, and back it with tests.
- Keep `sim` dependency-free and deterministic (integer math, fixed 100 Hz tick).
- Log progress at the end of each session in `docs/PROGRESS.md` (what was done,
  what is next, open questions), so the next session can pick up.
