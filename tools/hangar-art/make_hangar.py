#!/usr/bin/env python3
"""Draw the hangar ("Hangar 18") pixel art as PNG layers.

Writes, next to the game's other hangar files (assets/hangar/):
  back.png    the room: ceiling, walls, stations, open doors, floor, runway
  front.png   pieces standing in front of the ships (ladders, crates)
  anims/*.png small sprite sheets (frames side by side) for the moving parts

All art is new (inspired by Raptor's hangar and Star Wars game hangars,
nothing copied), drawn at 640 x 360 with hard pixels in colours taken from
SubSpace's own tileset. Rerun after changing this file:

    python3 tools/hangar-art/make_hangar.py            # write the layers
    python3 tools/hangar-art/make_hangar.py --preview out.png
        # also a 2x picture with the ships placed from layout.txt

The owner may repaint any PNG instead; the game uses whatever is there.
"""

import os
import random
import sys

from PIL import Image, ImageDraw

ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
OUT = os.path.join(ROOT, "assets", "hangar")
W, H = 640, 360
VP = (320, 96)  # vanishing point (eye level, just above the doors' middle)

# Colours from tiles.bm2 (SubSpace's own walls) plus a few lights.
BLACK = (0, 0, 0)
SPACE = (2, 2, 8)
G0 = (18, 18, 24)
G1 = (28, 28, 34)
G2 = (40, 40, 46)
G3 = (49, 49, 41)
G4 = (57, 57, 57)
G5 = (66, 66, 66)
G6 = (82, 82, 82)
G7 = (107, 99, 99)
G8 = (132, 132, 132)
G9 = (148, 148, 148)
B0 = (30, 30, 58)
B1 = (57, 57, 99)
B2 = (66, 66, 123)
B3 = (90, 90, 160)
B4 = (148, 148, 214)
RUST = (115, 24, 0)
RUST2 = (82, 24, 24)
ORANGE = (148, 99, 8)
YELLOW = (200, 160, 30)
GREEN = (40, 200, 70)
GREEN_D = (10, 60, 20)
GREEN_M = (24, 110, 40)
CYAN = (60, 170, 220)
RED = (210, 40, 30)
WHITE = (230, 230, 230)

FAR_L, FAR_R, FAR_T, FAR_B = 160, 480, 24, 150  # far wall
DOOR_L, DOOR_R, DOOR_T = 218, 422, 46  # the open doors in the far wall


def lerp(a, b, t):
    return a + (b - a) * t


def floor_edge_left(y):
    """x of the left wall's foot at height y (floor meets wall)."""
    return int(lerp(FAR_L, 0, (y - FAR_B) / 100))


def floor_edge_right(y):
    return int(lerp(FAR_R, W, (y - FAR_B) / 100))


def runway_edges(y):
    t = (y - FAR_B) / (H - FAR_B)
    return int(lerp(298, 232, t)), int(lerp(342, 408, t))


def toward_vp(x, y, t):
    """The point a fraction t of the way from (x, y) to the vanishing point."""
    return (int(lerp(x, VP[0], t)), int(lerp(y, VP[1], t)))


def draw_ceiling(d):
    d.polygon([(0, 0), (W, 0), (FAR_R, FAR_T), (FAR_L, FAR_T)], fill=G0)
    # Beams running to the far wall.
    for x in range(-200, W + 240, 80):
        d.line([(x, 0), toward_vp(x, 0, 0.75)], fill=G2)
    # Cross girders, closer together toward the back.
    for t in (0.25, 0.5, 0.66, 0.78):
        y = int(lerp(0, FAR_T, t))
        d.line([(int(lerp(0, FAR_L, t)), y), (int(lerp(W, FAR_R, t)), y)], fill=G2)
    # Light strips.
    for x in (120, 520):
        a, b = (x, 0), toward_vp(x, 0, 0.72)
        d.line([a, b], fill=B3)
        d.line([(a[0] + 1, a[1]), (b[0] + 1, b[1])], fill=B4)


def panel_wall(d, poly, base, line):
    d.polygon(poly, fill=base)


def draw_far_wall(d, img):
    d.rectangle([FAR_L, FAR_T, FAR_R, FAR_B], fill=G3)
    for x in range(FAR_L, FAR_R, 20):
        d.line([(x, FAR_T), (x, FAR_B)], fill=G2)
    for y in (FAR_T + 10, 70, 110):
        d.line([(FAR_L, y), (FAR_R, y)], fill=G2)
    # Trim band (SubSpace purple-blue) along the top.
    d.rectangle([FAR_L, FAR_T, FAR_R, FAR_T + 4], fill=B1)
    d.line([(FAR_L, FAR_T + 4), (FAR_R, FAR_T + 4)], fill=B3)
    # The open doors: space beyond.
    d.rectangle([DOOR_L, DOOR_T, DOOR_R, FAR_B], fill=SPACE)
    rnd = random.Random(18)
    for _ in range(90):
        x = rnd.randrange(DOOR_L + 2, DOOR_R - 2)
        y = rnd.randrange(DOOR_T + 2, FAR_B - 18)
        c = rnd.choice([(90, 90, 110), (150, 150, 170), (60, 60, 80), WHITE])
        img.putpixel((x, y), c)
    # A planet's edge low on the right.
    d.ellipse([350, 108, 520, 260], fill=(26, 30, 60))
    d.ellipse([354, 110, 520, 262], fill=(18, 22, 46))
    for i in range(30):
        x = 360 + i * 2
        y = int(112 + (i * 1.8))
        if DOOR_L < x < DOOR_R:
            img.putpixel((x, min(y, FAR_B - 1)), B2)
    d.rectangle([DOOR_R + 1, DOOR_T, FAR_R, FAR_B], fill=G3)
    for x in range(DOOR_R + 1, FAR_R, 20):
        d.line([(x, DOOR_T), (x, FAR_B)], fill=G2)
    # The runway outside, going to the horizon.
    for y in range(FAR_B - 6, FAR_B):
        t = (y - (FAR_B - 6)) / 6
        l, r = int(lerp(306, 298, t)), int(lerp(334, 342, t))
        d.line([(l, y), (r, y)], fill=G2)
        if y % 3 == 0:
            img.putpixel((l - 1, y), CYAN)
            img.putpixel((r + 1, y), CYAN)
    # Door frame: hazard stripes on the sides, the slid-up door at the top.
    d.rectangle([DOOR_L - 8, DOOR_T, DOOR_L - 1, FAR_B], fill=G1)
    d.rectangle([DOOR_R + 1, DOOR_T, DOOR_R + 8, FAR_B], fill=G1)
    for y in range(DOOR_T, FAR_B, 8):
        for x0 in (DOOR_L - 8, DOOR_R + 1):
            d.polygon([(x0, y), (x0 + 7, y + 3), (x0 + 7, y + 6), (x0, y + 3)], fill=YELLOW)
    d.rectangle([DOOR_L - 8, DOOR_T - 12, DOOR_R + 8, DOOR_T - 1], fill=G5)
    for x in range(DOOR_L - 8, DOOR_R + 8, 6):
        d.line([(x, DOOR_T - 12), (x, DOOR_T - 1)], fill=G4)
    d.line([(DOOR_L - 8, DOOR_T - 1), (DOOR_R + 8, DOOR_T - 1)], fill=BLACK)
    # "HANGAR 18" plate above the doors.
    d.rectangle([292, FAR_T + 7, 348, FAR_T + 17], fill=G1, outline=B2)


def wall_point(side, x_frac, height_frac):
    """A point on a side wall. x_frac 0 = near screen edge, 1 = far wall;
    height_frac 0 = floor, 1 = ceiling line."""
    if side == "L":
        x = lerp(0, FAR_L, x_frac)
        foot = lerp(250, FAR_B, x_frac)
        top = lerp(0, FAR_T, x_frac)
    else:
        x = lerp(W, FAR_R, x_frac)
        foot = lerp(250, FAR_B, x_frac)
        top = lerp(0, FAR_T, x_frac)
    return (int(x), int(lerp(foot, top, height_frac)))


def wall_quad(side, f0, f1, h0, h1):
    return [
        wall_point(side, f0, h0),
        wall_point(side, f1, h0),
        wall_point(side, f1, h1),
        wall_point(side, f0, h1),
    ]


def draw_side_walls(d):
    for side in "LR":
        d.polygon(wall_quad(side, 0, 1, 0, 1), fill=G2)
        # Vertical panel seams.
        for f in (0.12, 0.25, 0.38, 0.5, 0.62, 0.74, 0.86):
            d.line([wall_point(side, f, 0), wall_point(side, f, 1)], fill=G1)
        # Horizontal bands, converging to the far wall.
        for h in (0.18, 0.55, 0.8):
            d.line([wall_point(side, 0, h), wall_point(side, 1, h)], fill=G1)
        # Purple-blue trim along the top and a skirting along the floor.
        d.polygon(wall_quad(side, 0, 1, 0.92, 1.0), fill=B1)
        d.line([wall_point(side, 0, 0.92), wall_point(side, 1, 0.92)], fill=B3)
        d.polygon(wall_quad(side, 0, 1, 0.0, 0.04), fill=G1)
        d.line([wall_point(side, 0, 0.04), wall_point(side, 1, 0.04)], fill=B2)


def draw_floor(d, img):
    floor = [(FAR_L, FAR_B), (FAR_R, FAR_B), (W, 250), (W, H), (0, H), (0, 250)]
    d.polygon(floor, fill=G1)
    # Floor plates on their own layer, cut to the floor's shape.
    plates = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    pd = ImageDraw.Draw(plates)
    for x in range(-640, 1280 + 1, 48):
        x_far = int(lerp(x, VP[0], (FAR_B - H) / (VP[1] - H)))
        pd.line([(x, H), (x_far, FAR_B)], fill=G0 + (255,))
    # Rows of plates at even depths: y = eye + height / depth.
    last = H + 10
    for k in range(40):
        y = int(VP[1] + (H - VP[1]) / (1 + 0.3 * k))
        if y < FAR_B + 2 or last - y < 4:
            break
        pd.line([(0, y), (W, y)], fill=G0 + (255,))
        last = y
    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).polygon(floor, fill=255)
    img.paste(plates, (0, 0), Image.composite(plates.split()[3], mask, mask).point(lambda v: v))
    # Runway: lighter, yellow edge dashes, white centre dashes, lights.
    for y in range(FAR_B, H):
        l, r = runway_edges(y)
        d.line([(l, y), (r, y)], fill=G2)
        if (y // 6) % 2 == 0:
            img.putpixel((l, y), YELLOW)
            img.putpixel((r, y), YELLOW)
        c = 320
        t = (y - FAR_B) / (H - FAR_B)
        if (int((y - FAR_B) ** 0.8) // 5) % 2 == 0:
            w = max(1, int(lerp(1, 3, t)))
            d.line([(c - w // 2, y), (c + w // 2, y)], fill=G6)
    for i in range(1, 12):
        y = int(FAR_B + (H - FAR_B) * (i / 12) ** 1.4)
        l, r = runway_edges(y)
        for x in (l - 3, r + 3):
            img.putpixel((x, y), CYAN)


def runway_text(img, font):
    """SELECT SHIP WHEN READY, faint, painted on the runway near the bottom
    (letters widened and squashed for perspective)."""
    for text, y in (("SELECT SHIP", 290), ("WHEN READY", 306)):
        layer = Image.new("L", (len(text) * 8, 12), 0)
        for i, ch in enumerate(text):
            layer.paste(font(ch).split()[3], (i * 8, 0))
        layer = layer.resize((layer.width * 2, 12), Image.NEAREST)
        paint = Image.new("RGBA", layer.size, (170, 170, 140, 0))
        paint.putalpha(layer.point(lambda v: 100 if v else 0))
        img.alpha_composite(paint, (320 - layer.width // 2, y))


def plate_text(img, font, text, cx, y, colour):
    """Small sign text from the game's font, centred on cx."""
    layer = Image.new("L", (len(text) * 8, 12), 0)
    for i, ch in enumerate(text):
        layer.paste(font(ch).split()[3], (i * 8, 0))
    paint = Image.new("RGBA", layer.size, colour + (0,))
    paint.putalpha(layer)
    img.alpha_composite(paint, (cx - layer.width // 2, y))


def tallfont_glyphs():
    """White glyphs from the game's own tallfont.bm2 (8 x 12, chars 32-127,
    48 per row)."""
    sheet = Image.open(os.path.join(ROOT, "assets", "graphics", "tallfont.bm2")).convert("RGB")

    def glyph(ch):
        i = ord(ch) - 32
        x, y = (i % 48) * 8, (i // 48) * 12
        g = sheet.crop((x, y, x + 8, y + 12))
        out = Image.new("RGBA", g.size, (0, 0, 0, 0))
        for yy in range(12):
            for xx in range(8):
                p = g.getpixel((xx, yy))
                if sum(p) > 120:
                    out.putpixel((xx, yy), (255, 255, 255, 255))
        return out

    return glyph


def parking_marks(d, layout):
    """A painted outline and number under each ship's spot."""
    for n, (ship, x, y, frame, scale) in enumerate(layout["spots"]):
        hw = 18 * scale + 4
        hh = 7 * scale + 3
        top = y + 8 * scale
        quad = [(x - hw + 6, top), (x + hw - 6, top), (x + hw, top + hh), (x - hw, top + hh)]
        d.polygon(quad, outline=(120, 100, 30))
        layout.setdefault("numbers", []).append((n + 1, x - hw + 2, top + hh - 9))


# --- stations (painted into the walls; names appear in the game) ----------


def station_workshop(d):
    # Big doorway on the near left wall, a lit workshop inside.
    q = wall_quad("L", 0.06, 0.38, 0.04, 0.62)
    d.polygon(q, fill=(36, 30, 22))
    inner = wall_quad("L", 0.09, 0.35, 0.04, 0.56)
    d.polygon(inner, fill=(60, 48, 30))
    # Tool wall inside: hanging tools.
    for f in (0.12, 0.17, 0.22, 0.27, 0.32):
        a = wall_point("L", f, 0.48)
        d.line([a, (a[0], a[1] + 8)], fill=G7)
    d.polygon(wall_quad("L", 0.06, 0.38, 0.62, 0.68), fill=ORANGE)


def station_mapmaking(d):
    # A wall console with a green map grid screen.
    d.polygon(wall_quad("L", 0.46, 0.7, 0.04, 0.32), fill=G4)
    d.polygon(wall_quad("L", 0.46, 0.7, 0.32, 0.72), fill=G0)
    scr = wall_quad("L", 0.48, 0.68, 0.36, 0.68)
    d.polygon(scr, fill=GREEN_D)
    for f in (0.52, 0.56, 0.6, 0.64):
        d.line([wall_point("L", f, 0.37), wall_point("L", f, 0.67)], fill=GREEN_M)
    for h in (0.44, 0.52, 0.6):
        d.line([wall_point("L", 0.48, h), wall_point("L", 0.68, h)], fill=GREEN_M)


def station_engineering(d):
    # A far doorway with a machine and pipes.
    d.polygon(wall_quad("L", 0.76, 0.94, 0.04, 0.6), fill=(30, 34, 40))
    d.polygon(wall_quad("L", 0.79, 0.91, 0.04, 0.4), fill=G5)
    for h in (0.12, 0.2, 0.28):
        d.line([wall_point("L", 0.79, h), wall_point("L", 0.91, h)], fill=G7)
    d.line([wall_point("L", 0.76, 0.6), wall_point("L", 0.94, 0.6)], fill=ORANGE)


def station_archive(d):
    # Far right: a records room door with a terminal.
    d.polygon(wall_quad("R", 0.76, 0.94, 0.04, 0.6), fill=(28, 28, 44))
    for h in (0.1, 0.2, 0.3, 0.4, 0.5):
        d.line([wall_point("R", 0.78, h), wall_point("R", 0.92, h)], fill=B1)
    d.line([wall_point("R", 0.76, 0.6), wall_point("R", 0.94, 0.6)], fill=B3)


def station_storage(d):
    # A roll-up shutter with crates in front of it.
    d.polygon(wall_quad("R", 0.46, 0.7, 0.04, 0.62), fill=G5)
    for h in [0.08 + 0.05 * i for i in range(11)]:
        d.line([wall_point("R", 0.46, h), wall_point("R", 0.7, h)], fill=G4)
    d.polygon(wall_quad("R", 0.46, 0.7, 0.62, 0.66), fill=YELLOW)


def station_deployment(d):
    # Near right: launch control console with a big status screen.
    d.polygon(wall_quad("R", 0.06, 0.38, 0.04, 0.3), fill=G4)
    d.polygon(wall_quad("R", 0.08, 0.36, 0.34, 0.7), fill=G0)
    d.polygon(wall_quad("R", 0.1, 0.34, 0.37, 0.67), fill=(10, 24, 44))
    for h in (0.42, 0.5, 0.58):
        d.line([wall_point("R", 0.12, h), wall_point("R", 0.3, h)], fill=CYAN)
    d.polygon(wall_quad("R", 0.06, 0.38, 0.7, 0.74), fill=GREEN_M)


# --- foreground -----------------------------------------------------------


def ladder(d, x, y_top, y_bottom, lean=6):
    d.line([(x, y_top), (x - lean, y_bottom)], fill=G8)
    d.line([(x + 7, y_top), (x + 7 - lean, y_bottom)], fill=G8)
    for y in range(y_top + 3, y_bottom, 5):
        t = (y - y_top) / (y_bottom - y_top)
        off = int(lean * t)
        d.line([(x - off, y), (x + 7 - off, y)], fill=G6)


def crate(d, x, y, w, h):
    d.rectangle([x, y, x + w, y + h], fill=(70, 56, 30), outline=(40, 30, 16))
    d.line([(x, y), (x + w, y + h)], fill=(50, 40, 20))
    d.line([(x + w, y), (x, y + h)], fill=(50, 40, 20))
    d.rectangle([x, y - 3, x + w, y], fill=(90, 72, 40))


def draw_front(layout):
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    spots = layout["spots"]
    # Ladders against the near-left Warbird and the near-right Spider.
    for ship, x, y, frame, scale in spots:
        if ship == 0:
            ladder(d, x + 26, y - 6, y + 36)
        if ship == 2:
            ladder(d, x - 34, y - 4, y + 36, lean=-6)
    # Crates and a tool cart in the near corners.
    crate(d, 8, 300, 26, 20)
    crate(d, 30, 312, 22, 18)
    crate(d, 596, 296, 30, 22)
    d.rectangle([560, 322, 590, 332], fill=G5, outline=G3)
    for x in (564, 586):
        d.ellipse([x - 2, 331, x + 2, 335], fill=G1)
    return img


# --- animations -----------------------------------------------------------


def sheet(frames, fw, fh):
    return Image.new("RGBA", (fw * frames, fh), (0, 0, 0, 0))


def anim_door_light():
    s = sheet(2, 4, 4)
    d = ImageDraw.Draw(s)
    d.rectangle([0, 0, 3, 3], fill=RED)
    d.rectangle([1, 1, 2, 2], fill=(255, 160, 120))
    d.rectangle([4, 0, 7, 3], fill=(60, 10, 8))
    return s


def anim_sparks():
    s = sheet(4, 12, 12)
    rnd = random.Random(7)
    for f in range(4):
        for _ in range(9 if f < 3 else 2):
            x, y = 6 + rnd.randint(-5, 5), 6 + rnd.randint(-5, 5)
            c = rnd.choice([(255, 240, 160), (255, 200, 60), WHITE, CYAN])
            s.putpixel((f * 12 + x, y), c + (255,))
        s.putpixel((f * 12 + 6, 6), WHITE + (255,))
    return s


def person(d, ox, oy, arm_up, body, skin=(200, 160, 120), tool=False):
    """A tiny 10 x 20 mechanic: helmet, body, legs, one moving arm."""
    d.rectangle([ox + 3, oy + 1, ox + 6, oy + 4], fill=skin)
    d.rectangle([ox + 3, oy + 0, ox + 6, oy + 1], fill=YELLOW)
    d.rectangle([ox + 2, oy + 5, ox + 7, oy + 12], fill=body)
    d.rectangle([ox + 2, oy + 13, ox + 3, oy + 19], fill=G3)
    d.rectangle([ox + 6, oy + 13, ox + 7, oy + 19], fill=G3)
    d.line([(ox + 1, oy + 6), (ox + 1, oy + 11)], fill=body)
    if arm_up:
        d.line([(ox + 8, oy + 6), (ox + 9, oy + 2)], fill=body)
        if tool:
            d.line([(ox + 9, oy + 1), (ox + 9, oy - 1)], fill=G8)
    else:
        d.line([(ox + 8, oy + 6), (ox + 9, oy + 10)], fill=body)
        if tool:
            d.line([(ox + 9, oy + 11), (ox + 9, oy + 13)], fill=G8)


def anim_mechanic():
    s = sheet(4, 10, 21)
    d = ImageDraw.Draw(s)
    for f, up in enumerate([False, True, True, False]):
        person(d, f * 10, 1, up, (40, 90, 150), tool=True)
    return s


def anim_welder():
    """A crouching mechanic with a torch (sparks are drawn separately)."""
    s = sheet(2, 12, 14)
    d = ImageDraw.Draw(s)
    for f in range(2):
        ox = f * 12
        d.rectangle([ox + 2, 0, ox + 6, 4], fill=G6)  # welding mask
        d.rectangle([ox + 3, 2, ox + 5, 3], fill=(20, 60, 20))
        d.rectangle([ox + 1, 5, ox + 7, 10], fill=(150, 80, 30))
        d.rectangle([ox + 1, 11, ox + 8, 13], fill=G3)
        d.line([(ox + 7, 7), (ox + 11, 6 - f)], fill=G8)
    return s


def anim_cart():
    """A small cargo robot rolling along the floor."""
    s = sheet(2, 18, 12)
    d = ImageDraw.Draw(s)
    for f in range(2):
        ox = f * 18
        d.rectangle([ox + 1, 2, ox + 16, 8], fill=G5, outline=G3)
        d.rectangle([ox + 3, 0, ox + 8, 2], fill=ORANGE)
        d.point((ox + 14, 4), fill=GREEN if f == 0 else GREEN_D)
        for wx in (ox + 3, ox + 13):
            d.rectangle([wx, 9, wx + 2, 11], fill=G1)
            d.point((wx + (f % 2) + 0, 10), fill=G6)
    return s


def anim_drone():
    """A hovering repair drone with a blinking eye."""
    s = sheet(4, 12, 10)
    d = ImageDraw.Draw(s)
    for f in range(4):
        ox = f * 12
        d.ellipse([ox + 2, 2, ox + 9, 7], fill=G6, outline=G4)
        d.point((ox + 5, 4), fill=RED if f % 2 == 0 else (90, 20, 10))
        d.line([(ox + 1, 2 - (f % 2)), (ox + 3, 2)], fill=G8)
        d.line([(ox + 8, 2), (ox + 10, 2 - (f % 2))], fill=G8)
        d.point((ox + 5, 8 + (f % 2)), fill=CYAN)
    return s


def anim_screen():
    """Map Making's screen: a scanning line over the grid."""
    s = sheet(6, 16, 4)
    for f in range(6):
        for x in range(16):
            if x == f * 3:
                for y in range(4):
                    s.putpixel((f * 16 + x, y), GREEN + (200,))
    return s


def anim_pilot():
    """A pilot walking slowly between ships."""
    s = sheet(4, 10, 21)
    d = ImageDraw.Draw(s)
    for f in range(4):
        person(d, f * 10, 1, f % 2 == 1, (150, 40, 40))
    return s


ANIMS = {
    "door_light.png": anim_door_light,
    "sparks.png": anim_sparks,
    "mechanic.png": anim_mechanic,
    "welder.png": anim_welder,
    "cart.png": anim_cart,
    "drone.png": anim_drone,
    "screen.png": anim_screen,
    "pilot.png": anim_pilot,
}


# --- layout ---------------------------------------------------------------


def read_layout():
    spots, anims, stations = [], [], []
    with open(os.path.join(OUT, "layout.txt")) as f:
        for raw in f:
            line = raw.split("#")[0].strip()
            if not line:
                continue
            w = line.split()
            if w[0] == "spot":
                spots.append(tuple(int(v) for v in w[1:6]))
            elif w[0] == "anim":
                pts = [tuple(int(v) for v in p.split(",")) for p in w[6:]]
                anims.append((w[1], int(w[2]), int(w[3]), int(w[4]), int(w[5]), pts))
            elif w[0] == "station":
                q = line.split('"')
                nums = [int(v) for v in q[2].split()]
                stations.append((q[1], nums))
    return {"spots": spots, "anims": anims, "stations": stations}


def main():
    layout = read_layout()
    os.makedirs(os.path.join(OUT, "anims"), exist_ok=True)
    back = Image.new("RGBA", (W, H), BLACK + (255,))
    d = ImageDraw.Draw(back)
    draw_ceiling(d)
    draw_side_walls(d)
    draw_far_wall(d, back)
    for st in (
        station_workshop,
        station_mapmaking,
        station_engineering,
        station_archive,
        station_storage,
        station_deployment,
    ):
        st(d)
    draw_floor(d, back)
    parking_marks(d, layout)
    glyph = tallfont_glyphs()
    runway_text(back, glyph)
    plate_text(back, glyph, "HANGAR 18", 320, FAR_T + 6, (120, 120, 190))
    for n, x, y in layout["numbers"]:
        plate_text(back, glyph, str(n), x + 4, y, (120, 100, 30))
    back.save(os.path.join(OUT, "back.png"))
    front = draw_front(layout)
    front.save(os.path.join(OUT, "front.png"))
    for name, make in ANIMS.items():
        make().save(os.path.join(OUT, "anims", name))
    if "--preview" in sys.argv:
        preview(layout, back, front, sys.argv[sys.argv.index("--preview") + 1])


def preview(layout, back, front, path):
    """The picture as the game will compose it (first animation frames),
    at 2x."""
    img = back.copy()
    gfx = os.path.join(ROOT, "assets", "graphics")
    rolls = ["wb", "jv", "sp", "lv", "te", "we", "nw", "sh"]
    for ship, x, y, frame, scale in layout["spots"]:
        if ship < 8:
            sheet_img = Image.open(os.path.join(gfx, rolls[ship] + "roll.bm2")).convert("RGB")
            fx, fy = (frame % 10) * 36, (frame // 10) * 36
            pic = sheet_img.crop((fx, fy, fx + 36, fy + 36))
            size = (36 * scale, 36 * scale)
        else:
            sheet_img = Image.open(os.path.join(gfx, "nightwasp.png")).convert("RGB")
            pic = sheet_img.crop((0, 0, 36, 36))
            size = (36 * scale, 24 * scale)
        pic = pic.resize(size, Image.NEAREST)
        mask = pic.convert("L").point(lambda v: 255 if v > 0 else 0)
        img.paste(pic, (x - size[0] // 2, y - size[1] // 2), mask)
    for name, fw, fh, frames, ticks, pts in layout["anims"]:
        s = Image.open(os.path.join(OUT, "anims", name))
        fr = s.crop((0, 0, fw, fh))
        img.paste(fr, (pts[0][0] - fw // 2, pts[0][1] - fh // 2), fr)
    img.alpha_composite(front)
    img.resize((W * 2, H * 2), Image.NEAREST).save(path)


if __name__ == "__main__":
    main()
