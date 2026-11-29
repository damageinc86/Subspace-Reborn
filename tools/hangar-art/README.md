# Hangar art tool

`make_hangar.py` draws the hangar's pixel art (640 x 360) into
`assets/hangar/`: `back.png` (the room), `front.png` (things standing in
front of the ships) and `anims/*.png` (moving parts, frames side by side).
Positions come from `assets/hangar/layout.txt`.

    python3 tools/hangar-art/make_hangar.py                  # write the layers
    python3 tools/hangar-art/make_hangar.py --preview out.png  # plus a 2x preview

Needs Python 3 with Pillow. Any of the PNGs can be repainted by hand
instead (keep the size; transparent where empty): the game uses whatever
is in the folder. Rerunning the tool overwrites them.
