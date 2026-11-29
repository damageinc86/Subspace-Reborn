# Subspace Reborn

A ground-up re-programming of the classic SubSpace / Continuum: original
physics, modern easy hosting, built-in editors and game modes.

Status: early development (Milestone 4 of 8 under way). See `docs/DESIGN.md` for the
plan and `docs/PROGRESS.md` for what is done.

## Licence

Free forever, for the love of the game. The whole project is under the
Stardock Shared Source Stellar Frontier License (see `LICENSE`): use,
change and share it for any non-commercial purpose; nobody may charge for
it or for access to its servers; derivatives keep the same terms and
publish their source.

## Trying it

Download the zip for your computer from **Releases**, unzip it, and run
`subspace-reborn`. Arrow keys fly, Shift is the afterburner, Esc then 1-9
changes ship, and typing chats.

To see the original graphics, put the `graphics` folder from SubSpace /
Continuum (with `tiles.bm2` and `ships.bm2`) next to the program.

## For developers

    cargo test      # run the physics tests
    cargo run --bin subspace-reborn

Downloads for Windows, macOS and Linux appear under **Releases** when a
release is published on GitHub.
