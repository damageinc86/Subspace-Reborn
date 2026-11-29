#!/usr/bin/env python3
"""Draw the hangar ("Hangar 18") as DOS-era pixel art, seen from above.

Top-down, like the game itself, so the ships are shown exactly as the
original pictures draw them (owner, 2026-11-29). The floor is built as a
height map with materials, lit (sun from the top left, pools from ceiling
lamps, shadows, corners darkened) and reduced to a small palette with
ordered dithering, the way 1990s games pre-rendered their screens.

Writes into assets/hangar/:
  back.png     the hangar floor, walls and stations
  front.png    things above the ships (nothing yet; kept for repaints)
  anims/*.png  moving parts (frames side by side)
  layout.txt   where ships, stations and moving parts sit

    python3 tools/hangar-art/make_hangar.py            # moving parts only
    python3 tools/hangar-art/make_hangar.py --room [--preview out.png]
        # also draw our own top-down room (back.png, front.png, layout.txt);
        # since 2026-11-29 the background is the owner's own picture, so
        # this overwrites it: only for experiments.

Needs Python 3 with Pillow and numpy. All art is new.
"""

import os
import random
import sys

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(__file__))
import render3d as r3  # noqa: E402  (palette and dithering)

ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
OUT = os.path.join(ROOT, "assets", "hangar")
W, H = 640, 360

# --- the plan (picture pixels) ---------------------------------------------

WALL = 16  # side wall thickness
TOP = 14  # top wall
BAY = 92  # stations' bay ends here (y)
MOUTH = 344  # the open mouth of the hangar starts here (y)
RUN0, RUN1 = 290, 350  # runway

# Parking pads: (ship index, centre x, centre y). Ships face the mouth.
PADS = [
    (0, 214, 162),
    (1, 112, 162),
    (2, 426, 162),
    (3, 528, 162),
    (4, 214, 266),
    (5, 112, 266),
    (6, 426, 266),
    (7, 528, 266),
]
PAD = 42  # half size
LIFT = (8, 320, 52)  # the Nightwasp on its lift

# Stations along the top wall, left to right (arrow-key order).
STATIONS = [
    ("Workshop", 16, 104),
    ("Map Making", 106, 194),
    ("Engineering", 196, 272),
    ("Archive & Records", 368, 444),
    ("Storage Depot", 446, 534),
    ("Deployment", 536, 624),
]

YELLOW = (214, 176, 44)
TEAL = (60, 196, 186)


def col(c):
    return np.array(c, float)


class Plan:
    """Height (h), albedo (alb) and glow (emi) for every pixel."""

    def __init__(self):
        self.h = np.zeros((H, W))
        self.alb = np.zeros((H, W, 3))
        self.emi = np.zeros((H, W, 3))
        self.yy, self.xx = np.mgrid[0:H, 0:W]

    def rect(self, x0, y0, x1, y1):
        return (self.xx >= x0) & (self.xx < x1) & (self.yy >= y0) & (self.yy < y1)

    def circle(self, cx, cy, r):
        return (self.xx - cx) ** 2 + (self.yy - cy) ** 2 < r * r

    def put(self, m, colour, h=None, glow=None):
        self.alb[m] = colour
        if h is not None:
            self.h[m] = h
        if glow is not None:
            self.emi[m] = glow

    def box(self, x0, y0, x1, y1, h, colour, bevel=True):
        """A raised block with a lighter rim on top."""
        m = self.rect(x0, y0, x1, y1)
        self.put(m, colour, h)
        if bevel:
            inner = self.rect(x0 + 1, y0 + 1, x1 - 1, y1 - 1)
            self.alb[m & ~inner] = np.minimum(col(colour) * 1.25, 255)


def frac(a):
    return a - np.floor(a)


def noise(a, b):
    h = (np.floor(a).astype(np.int64) * 73856093) ^ (np.floor(b).astype(np.int64) * 19349663)
    return ((h * 2654435761) % 1000) / 1000.0


def hazard(p, m, period=8):
    stripe = frac((p.xx + p.yy) / period) < 0.5
    p.alb[m & stripe] = YELLOW
    p.alb[m & ~stripe] = (34, 34, 36)


def floor(p):
    x, y = p.xx, p.yy
    p.alb[:] = col((96, 98, 104)) + (noise(x / 32, y / 32) - 0.5)[..., None] * 16
    seam = (x % 32 == 0) | (y % 32 == 0)
    p.alb[seam] = (62, 64, 70)
    p.h[seam] = -0.15
    bolt = ((x % 32) - 3) ** 2 + ((y % 32) - 3) ** 2 < 2
    p.alb[bolt] = (130, 132, 138)
    run = p.rect(RUN0, BAY, RUN1, H)
    p.alb[run] = col((60, 62, 68)) + (noise(x / 3, y / 3) - 0.5)[run][..., None] * 8
    p.h[run] = 0
    dash = p.rect(318, BAY, 322, H) & ((y // 14) % 2 == 0)
    p.alb[dash] = (200, 200, 190)
    for x0 in (RUN0 - 6, RUN1):
        hazard(p, p.rect(x0, BAY, x0 + 6, H), 10)
    for x0 in (RUN0 - 14, RUN1 + 11):
        p.put(p.rect(x0, BAY + 10, x0 + 3, MOUTH), TEAL, glow=(12, 46, 44))


def walls(p):
    x, y = p.xx, p.yy
    wall = (x < WALL) | (x >= W - WALL) | (y < TOP)
    base = col((88, 90, 100)) + (noise(x / 8, y / 24) - 0.5)[..., None] * 8
    p.alb[wall] = base[wall]
    p.h[wall] = 6.0
    ribs = wall & (((y % 24) < 2) | ((x % 24) < 2))
    p.alb[ribs] = (60, 62, 70)
    trim = p.rect(WALL - 3, TOP, WALL, H) | p.rect(W - WALL, TOP, W - WALL + 3, H)
    trim |= p.rect(WALL, TOP - 3, W - WALL, TOP)
    p.alb[trim] = (74, 74, 140)
    for py in (112, 214, 316):
        for x0 in (WALL, W - WALL - 12):
            p.box(x0, py - 8, x0 + 12, py + 8, 6.5, (128, 120, 108))
    for py in (60, 163, 265):
        for x0 in (WALL - 4, W - WALL + 1):
            p.put(p.rect(x0, py - 6, x0 + 3, py + 6), (230, 240, 255), glow=(160, 170, 180))


def mouth(p):
    """The open mouth at the bottom: hazard edge, rails, force field."""
    x, y = p.xx, p.yy
    edge = p.rect(WALL, MOUTH - 6, W - WALL, MOUTH)
    hazard(p, edge, 12)
    p.h[edge] = 0.1
    field = p.rect(WALL, MOUTH, W - WALL, H)
    shimmer = 0.55 + 0.45 * np.sin(x / 7.0 + y / 2.0) * np.sin(x / 23.0)
    blue = col((20, 40, 90)) + shimmer[..., None] * col((40, 70, 120))
    p.alb[field] = blue[field]
    p.emi[field] = (blue * 0.4)[field]
    p.h[field] = -0.4
    for rx in (W // 2 - 140, W // 2 + 136):
        p.put(p.rect(rx, MOUTH, rx + 4, H), (150, 152, 160), 0.3)
    for x0, x1 in ((WALL, WALL + 22), (W - WALL - 22, W - WALL)):
        p.box(x0, MOUTH - 4, x1, H, 3.0, (120, 122, 130))
        hazard(p, p.rect(x0 + 2, MOUTH - 2, x1 - 2, MOUTH + 2), 6)


def text(p, s, x, y, colour, glyph, strength=1.0):
    for i, ch in enumerate(s):
        g = np.array(glyph(ch).split()[3]) > 0
        sub = (slice(y, y + 12), slice(x + i * 8, x + i * 8 + 8))
        p.alb[sub][g] = p.alb[sub][g] * (1 - strength) + col(colour) * strength


def pads(p, glyph):
    # Numbered left to right, top row first.
    order = sorted(PADS, key=lambda t: (t[2], t[1]))
    for ship, cx, cy in PADS:
        n = order.index((ship, cx, cy))
        m = p.rect(cx - PAD, cy - PAD, cx + PAD, cy + PAD)
        p.alb[m] = p.alb[m] * 0.85 + col((40, 44, 52)) * 0.15
        p.h[m] = 0.08
        ring = m & ~p.rect(cx - PAD + 3, cy - PAD + 3, cx + PAD - 3, cy + PAD - 3)
        corner = (np.abs(p.xx - cx) > PAD - 14) & (np.abs(p.yy - cy) > PAD - 14)
        p.alb[ring & corner] = YELLOW
        p.alb[ring & ~corner] = (70, 74, 82)
        text(p, str(n + 1), cx - PAD + 6, cy + PAD - 16, (190, 160, 60), glyph)
        p.put(p.rect(cx - 16, cy + PAD - 2, cx + 16, cy + PAD), (120, 240, 230), glow=(30, 90, 86))
    lx, ly = LIFT[1], LIFT[2]
    disc = p.circle(lx, ly, 30)
    p.h[disc] = 0.15
    hazard(p, disc & ~p.circle(lx, ly, 26), 6)
    inner = p.circle(lx, ly, 26)
    p.alb[inner] = (70, 72, 80)
    p.alb[inner & ((p.yy % 4) == 0)] = (52, 54, 60)


# --- stations, seen from above ------------------------------------------------


def bay(p, x0, x1):
    """A station's room: its own floor, partitions, an open front."""
    m = p.rect(x0, TOP, x1, BAY)
    p.alb[m] = col((74, 76, 84)) + (noise(p.xx / 6, p.yy / 6) - 0.5)[m][..., None] * 6
    p.h[m] = 0
    grid = m & (((p.xx - x0) % 12 == 0) | ((p.yy - TOP) % 12 == 0))
    p.alb[grid] = (62, 64, 70)
    for x in (x0, x1 - 2):
        p.box(x, TOP, x + 2, BAY - 8, 2.5, (110, 112, 120), bevel=False)
    hazard(p, p.rect(x0, BAY - 3, x1, BAY), 6)


def workshop(p, x0, x1):
    bay(p, x0, x1)
    p.box(x0 + 6, TOP + 4, x1 - 6, TOP + 16, 1.6, (120, 96, 64))
    tools = [(170, 172, 180), (200, 70, 50), (60, 120, 200)]
    for i in range(7):
        tx = x0 + 10 + i * 11
        p.box(tx, TOP + 6, tx + 5, TOP + 12, 1.9, tools[i % 3])
    p.box(x0 + 8, TOP + 30, x0 + 30, TOP + 44, 1.2, (190, 60, 40))
    p.box(x1 - 34, TOP + 28, x1 - 10, TOP + 52, 1.4, (100, 102, 110))
    p.put(p.circle(x1 - 22, TOP + 40, 6), (150, 152, 160), 1.8)


def mapmaking(p, x0, x1):
    bay(p, x0, x1)
    cx, cy = (x0 + x1) // 2, TOP + 36
    p.box(cx - 30, cy - 20, cx + 30, cy + 20, 1.2, (60, 62, 70))
    top = p.rect(cx - 27, cy - 17, cx + 27, cy + 17)
    grid = top & (((p.xx - cx) % 6 == 0) | ((p.yy - cy) % 6 == 0))
    p.put(top, (16, 70, 30), glow=(8, 40, 14))
    p.put(grid, (80, 230, 100), glow=(30, 110, 40))
    for bx, by in ((cx - 12, cy - 6), (cx + 9, cy + 7)):
        p.put(p.rect(bx, by, bx + 3, by + 3), (240, 240, 120), glow=(120, 120, 40))
    for sx in (cx - 34, cx + 30):
        p.box(sx, cy - 6, sx + 4, cy + 6, 0.8, (40, 42, 48))


def engineering(p, x0, x1):
    bay(p, x0, x1)
    for cx, cy, r in ((x0 + 20, TOP + 22, 12), (x0 + 50, TOP + 22, 12)):
        m = p.circle(cx, cy, r)
        d = np.sqrt((p.xx - cx) ** 2 + (p.yy - cy) ** 2)
        p.h[m] = (2.5 - d / r * 1.2)[m]
        p.alb[m] = (130, 110, 90)
        core = m & (d < 3)
        p.alb[core] = (240, 140, 50)
        p.emi[core] = (120, 60, 10)
    for y0 in (TOP + 40, TOP + 48):
        p.box(x0 + 4, y0, x1 - 4, y0 + 4, 0.9, (170, 80, 30))
    p.box(x1 - 20, TOP + 4, x1 - 6, TOP + 14, 1.2, (80, 82, 90))
    p.put(p.rect(x1 - 18, TOP + 6, x1 - 8, TOP + 9), (240, 70, 50), glow=(120, 20, 10))


def archive(p, x0, x1):
    bay(p, x0, x1)
    books = [(200, 60, 50), (60, 100, 200), (210, 180, 60), (80, 160, 90), (150, 150, 230)]
    for row in range(3):
        y0 = TOP + 6 + row * 18
        p.box(x0 + 6, y0, x1 - 22, y0 + 8, 2.4, (70, 72, 110))
        for i in range((x1 - x0 - 30) // 4):
            bx = x0 + 7 + i * 4
            p.alb[y0 + 1 : y0 + 7, bx : bx + 3] = books[(i * 7 + row) % 5]
    p.box(x1 - 18, TOP + 20, x1 - 6, TOP + 40, 1.2, (60, 62, 70))
    p.put(p.rect(x1 - 16, TOP + 22, x1 - 8, TOP + 30), (110, 200, 250), glow=(40, 90, 120))


def storage(p, x0, x1):
    bay(p, x0, x1)
    rnd = random.Random(4)
    greens = [(96, 112, 84), (84, 100, 74), (110, 124, 96)]
    for gy in range(3):
        for gx in range(5):
            if rnd.random() < 0.18:
                continue
            cx, cy = x0 + 6 + gx * 16, TOP + 6 + gy * 18
            p.box(cx, cy, cx + 14, cy + 14, rnd.choice([1.4, 2.2, 3.0]), rnd.choice(greens))
            p.alb[p.rect(cx + 2, cy + 6, cx + 12, cy + 8)] = YELLOW if rnd.random() < 0.5 else (200, 200, 190)


def deployment(p, x0, x1):
    bay(p, x0, x1)
    cx = (x0 + x1) // 2
    d = np.sqrt((p.xx - cx) ** 2 + ((p.yy - (TOP + 4)) * 1.4) ** 2)
    arc = (d > 26) & (d < 38) & (p.yy > TOP + 2) & (p.yy < BAY - 6)
    p.put(arc, (90, 92, 100), 1.3)
    ang = np.arctan2(p.yy - TOP, p.xx - cx)
    scr = arc & (d > 29) & (d < 34) & (frac(ang * 8 / 6.283 * 6) < 0.7)
    p.put(scr, (90, 190, 250), glow=(40, 90, 130))
    p.put(p.rect(cx - 20, TOP + 1, cx + 20, TOP + 4), (110, 200, 250), 6.0, glow=(60, 110, 150))
    p.put(p.circle(cx, TOP + 14, 3), (240, 70, 50), 1.0, glow=(150, 30, 20))


STATION_DRAW = [workshop, mapmaking, engineering, archive, storage, deployment]


def props(p):
    """Crates, barrels and a fuel hose along the walls."""
    for x0, y0 in ((22, 318), (36, 326), (598, 316), (586, 326)):
        p.box(x0, y0, x0 + 12, y0 + 12, 1.4, (96, 112, 84))
    for cx, cy in ((26, 210), (614, 110), (30, 296)):
        d = np.sqrt((p.xx - cx) ** 2 + (p.yy - cy) ** 2)
        m = d < 5
        p.h[m] = (1.6 - d / 5)[m]
        p.alb[m] = (170, 60, 40)
    p.put(p.rect(WALL + 14, BAY + 2, WALL + 17, MOUTH - 12), (60, 60, 66), 0.4)


def runway_words(p, glyph):
    """SELECT SHIP WHEN READY, painted faintly down the runway."""
    for word, y in (("SELECT", 122), ("SHIP", 138), ("WHEN", 270), ("READY", 286)):
        text(p, word, 320 - len(word) * 4, y, (200, 204, 184), glyph, 0.3)


# --- lighting -----------------------------------------------------------------

LAMPS = [(x, y) for x in (112, 214, 320, 426, 528) for y in (60, 162, 266)]


def shade(p):
    h = p.h
    gy, gx = np.gradient(h)
    n = np.stack([-gx * 1.6, -gy * 1.6, np.ones_like(h)], -1)
    n /= np.linalg.norm(n, axis=-1, keepdims=True)
    sun = np.array([-0.45, -0.55, 0.7])
    sun /= np.linalg.norm(sun)
    li = 0.42 + 0.62 * (n @ sun).clip(0, 1)
    # Shadows cast toward the bottom right.
    shadow = np.zeros_like(h, bool)
    for k in range(1, 14):
        shifted = np.full_like(h, -9.0)
        shifted[k:, k:] = h[:-k, :-k]
        shadow |= shifted - k * 0.42 > h + 0.05
    li = np.where(shadow, li * 0.55, li)
    # Next to raised things is darker.
    pad = np.pad(h, 3, mode="edge")
    around = sum(pad[3 + dy : 3 + dy + H, 3 + dx : 3 + dx + W] for dy in (-3, 0, 3) for dx in (-3, 0, 3)) / 9.0
    li *= (1.0 - (around - h).clip(0, 3) * 0.12).clip(0.55, 1.0)
    for lx, ly in LAMPS:
        li += 0.55 * np.exp(-((p.xx - lx) ** 2 + (p.yy - ly) ** 2) / (2 * 46.0 ** 2))
    return p.alb * li[..., None] + p.emi


# --- moving parts, seen from above ------------------------------------------------

OUTLINE = (16, 16, 20)
STEEL = [(40, 42, 48), (96, 98, 106), (160, 162, 170), (210, 212, 220)]
BLUE = ((24, 50, 96), (44, 84, 150), (90, 140, 210))
ORANGE = ((96, 40, 8), (190, 90, 30), (240, 150, 70))
RED = ((90, 16, 16), (160, 40, 36), (220, 90, 80))


def sheet(frames, fw, fh):
    return Image.new("RGBA", (fw * frames, fh), (0, 0, 0, 0))


def crew(img, ox, oy, frame, suit, helmet, walking=True, arm=False):
    """A crew member from above (12 x 12): feet, shoulders, helmet."""
    d = ImageDraw.Draw(img)
    s0, s1, s2 = suit
    step = [0, 1, 0, -1][frame % 4] if walking else 0
    d.rectangle([ox + 3, oy + 7 + step, ox + 4, oy + 9 + step], fill=OUTLINE)
    d.rectangle([ox + 7, oy + 7 - step, ox + 8, oy + 9 - step], fill=OUTLINE)
    d.ellipse([ox + 1, oy + 3, ox + 10, oy + 9], fill=s1, outline=OUTLINE)
    d.line([(ox + 2, oy + 5), (ox + 4, oy + 4)], fill=s2)
    d.point((ox + 1, oy + 6 - step), fill=s0)
    if arm:
        d.line([(ox + 10, oy + 5), (ox + 11, oy + 2 + (frame % 2))], fill=s0)
        d.point((ox + 11, oy + 1 + (frame % 2)), fill=STEEL[3])
    else:
        d.point((ox + 10, oy + 6 + step), fill=s0)
    d.ellipse([ox + 3, oy + 2, ox + 8, oy + 7], fill=helmet, outline=OUTLINE)
    d.point((ox + 4, oy + 3), fill=(255, 255, 255))


def anim_mechanic():
    s = sheet(4, 12, 12)
    for f in range(4):
        crew(s, f * 12, 0, f, BLUE, YELLOW, walking=False, arm=True)
    return s


def anim_pilot():
    s = sheet(4, 12, 12)
    for f in range(4):
        crew(s, f * 12, 0, f, RED, (220, 220, 226))
    return s


def anim_welder():
    s = sheet(2, 12, 12)
    for f in range(2):
        crew(s, f * 12, 0, f, ORANGE, (70, 72, 80), walking=False, arm=True)
        ImageDraw.Draw(s).point((f * 12 + 5, 4), fill=(40, 120, 60))
    return s


def anim_sparks():
    s = sheet(4, 12, 12)
    rnd = random.Random(7)
    for f in range(4):
        for _ in range([9, 12, 7, 3][f]):
            a = rnd.uniform(0, 6.283)
            rr = rnd.uniform(1, 5)
            x = min(max(int(6 + rr * np.cos(a)), 0), 11)
            y = min(max(int(6 + rr * np.sin(a)), 0), 11)
            c = rnd.choice([(255, 244, 200), (255, 210, 80), (255, 255, 255), (120, 230, 255)])
            s.putpixel((f * 12 + x, y), c + (255,))
        if f < 3:
            s.putpixel((f * 12 + 6, 6), (255, 255, 255, 255))
    return s


def anim_cart():
    """A cargo robot from above, crates on its back."""
    s = sheet(2, 24, 14)
    d = ImageDraw.Draw(s)
    for f in range(2):
        o = f * 24
        d.rectangle([o + 1, 1, o + 22, 12], fill=(120, 122, 130), outline=OUTLINE)
        d.line([(o + 2, 2), (o + 21, 2)], fill=STEEL[3])
        d.rectangle([o + 3, 3, o + 10, 10], fill=(96, 112, 84), outline=OUTLINE)
        d.line([(o + 3, 3), (o + 10, 10)], fill=(60, 72, 52))
        d.rectangle([o + 11, 4, o + 16, 9], fill=YELLOW, outline=OUTLINE)
        d.rectangle([o + 18, 3, o + 21, 10], fill=(40, 42, 48))
        d.point((o + 20, 6), fill=(80, 250, 120) if f == 0 else (20, 90, 40))
        for wx in (o + 3, o + 17):
            d.line([(wx, 0), (wx + 3, 0)], fill=OUTLINE)
            d.line([(wx, 13), (wx + 3, 13)], fill=OUTLINE)
    return s


def anim_drone():
    """A repair drone from above with spinning rotors."""
    s = sheet(4, 16, 16)
    d = ImageDraw.Draw(s)
    for f in range(4):
        o = f * 16
        for rx, ry in ((3, 3), (12, 3), (3, 12), (12, 12)):
            if f % 2 == 0:
                d.line([(o + rx - 2, ry), (o + rx + 2, ry)], fill=STEEL[2])
            else:
                d.line([(o + rx, ry - 2), (o + rx, ry + 2)], fill=STEEL[2])
        d.line([(o + 3, 3), (o + 12, 12)], fill=STEEL[1])
        d.line([(o + 12, 3), (o + 3, 12)], fill=STEEL[1])
        d.ellipse([o + 5, 5, o + 10, 10], fill=(140, 142, 150), outline=OUTLINE)
        d.point((o + 7, 7), fill=(250, 70, 60) if f < 2 else (90, 20, 10))
    return s


def anim_beacon():
    """A blinking warning light."""
    s = sheet(2, 6, 6)
    d = ImageDraw.Draw(s)
    d.ellipse([0, 0, 5, 5], fill=(250, 90, 50), outline=(120, 20, 10))
    d.point((2, 2), fill=(255, 220, 190))
    d.ellipse([6, 0, 11, 5], fill=(90, 24, 14), outline=(50, 10, 6))
    return s


def anim_scan():
    """A sweeping scan line over the map table."""
    s = sheet(9, 54, 34)
    for f in range(9):
        x = f * 6 + 1
        for y in range(34):
            s.putpixel((f * 54 + x, y), (190, 255, 190, 200))
            s.putpixel((f * 54 + x + 1, y), (110, 250, 120, 110))
    return s


ANIMS = {
    "beacon.png": anim_beacon,
    "sparks.png": anim_sparks,
    "mechanic.png": anim_mechanic,
    "welder.png": anim_welder,
    "cart.png": anim_cart,
    "drone.png": anim_drone,
    "scan.png": anim_scan,
    "pilot.png": anim_pilot,
}


# --- layout -----------------------------------------------------------------------


def write_layout():
    lines = [
        "# Hangar layout: where everything sits in the 640 x 360 picture,",
        "# seen from above. Written by tools/hangar-art/make_hangar.py.",
        "# Ships: 0 Warbird, 1 Javelin, 2 Spider, 3 Leviathan, 4 Terrier,",
        "# 5 Weasel, 6 Lancaster, 7 Shark, 8 Nightwasp. A spot is the",
        "# ship's centre; ships face the mouth (bottom of the screen).",
        "",
        "# The runway: from below the screen (the open mouth) up the middle.",
        "door 320 400",
        "runway 320,400 320,110",
        "",
    ]
    for ship, cx, cy in PADS + [LIFT]:
        lines.append(f"spot {ship} {cx} {cy} 0 {1 if ship == 8 else 2}")
    lines.append("")
    for name, x0, x1 in STATIONS:
        lines.append(f'station "{name}" {x0} {TOP} {x1 - x0} {BAY - TOP} {(x0 + x1) // 2} {BAY + 4}')
    lines += [
        "",
        "# Moving parts: sheet, frame w h, frames, ticks per frame, path.",
        f"anim beacon.png 6 6 2 50 {WALL + 30},{MOUTH - 12}",
        f"anim beacon.png 6 6 2 50 {W - WALL - 30},{MOUTH - 12}",
        "anim beacon.png 6 6 2 35 320,52",
        "anim welder.png 12 12 2 20 252,170",
        "anim sparks.png 12 12 4 6 244,168",
        "anim mechanic.png 12 12 4 25 476,150",
        "anim pilot.png 12 12 4 15 160,214 268,214",
        "anim drone.png 16 16 4 4 490,40 490,54",
        "anim cart.png 24 14 2 15 60,326 580,326",
        "anim scan.png 54 34 9 10 150,50",
    ]
    with open(os.path.join(OUT, "layout.txt"), "w") as f:
        f.write("\n".join(lines) + "\n")


def read_layout():
    spots, anims = [], []
    with open(os.path.join(OUT, "layout.txt")) as f:
        for raw in f:
            w = raw.split("#")[0].split()
            if not w:
                continue
            if w[0] == "spot":
                spots.append(tuple(int(v) for v in w[1:6]))
            elif w[0] == "anim":
                pts = [tuple(int(v) for v in q.split(",")) for q in w[6:]]
                anims.append((w[1], int(w[2]), int(w[3]), pts))
    return spots, anims


def preview(back, path):
    """The picture as the game composes it (first frames), at 2x."""
    img = back.copy()
    gfx = os.path.join(ROOT, "assets", "graphics")
    ships = Image.open(os.path.join(gfx, "ships.bm2")).convert("RGB")
    wasp = Image.open(os.path.join(gfx, "nightwasp.png")).convert("RGB")
    spots, anims = read_layout()
    for ship, x, y, frame, scale in spots:
        if ship == 8:
            src = wasp.crop((0, 72, 36, 108))
        else:
            src = ships.crop((0, (ship * 4 + 2) * 36, 36, (ship * 4 + 2) * 36 + 36))
        a = np.array(src.convert("RGBA"))
        a[..., 3] = np.where(a[..., :3].sum(-1) > 0, 255, 0)
        w = 36 * scale
        pic = Image.fromarray(a).resize((w, w), Image.NEAREST)
        sh = np.array(pic)
        sh[..., :3] = 0
        sh[..., 3] = (sh[..., 3] > 0) * 115
        img.alpha_composite(Image.fromarray(sh), (x - w // 2 + 3 * scale, y - w // 2 + 3 * scale))
        img.alpha_composite(pic, (x - w // 2, y - w // 2))
    for name, fw, fh, pts in anims:
        fr = Image.open(os.path.join(OUT, "anims", name)).crop((0, 0, fw, fh))
        img.alpha_composite(fr, (pts[0][0] - fw // 2, pts[0][1] - fh // 2))
    img.resize((W * 2, H * 2), Image.NEAREST).save(path)


def tallfont_glyphs():
    sheet_img = Image.open(os.path.join(ROOT, "assets", "graphics", "tallfont.bm2")).convert("RGB")

    def glyph(ch):
        i = ord(ch) - 32
        x, y = (i % 48) * 8, (i // 48) * 12
        g = sheet_img.crop((x, y, x + 8, y + 12))
        out = Image.new("RGBA", g.size, (0, 0, 0, 0))
        for yy in range(12):
            for xx in range(8):
                if sum(g.getpixel((xx, yy))) > 120:
                    out.putpixel((xx, yy), (255, 255, 255, 255))
        return out

    return glyph


def main():
    os.makedirs(os.path.join(OUT, "anims"), exist_ok=True)
    for old in os.listdir(os.path.join(OUT, "anims")):
        if old.endswith(".png") and old not in ANIMS:
            os.remove(os.path.join(OUT, "anims", old))
    for name, make in ANIMS.items():
        make().save(os.path.join(OUT, "anims", name))
    if "--room" not in sys.argv:
        return
    glyph = tallfont_glyphs()
    p = Plan()
    floor(p)
    pads(p, glyph)
    runway_words(p, glyph)
    for (name, x0, x1), draw in zip(STATIONS, STATION_DRAW):
        draw(p, x0, x1)
    props(p)
    walls(p)
    mouth(p)
    back = Image.fromarray(r3.dither(shade(p).clip(0, 255), r3.palette())).convert("RGBA")
    back.save(os.path.join(OUT, "back.png"))
    Image.new("RGBA", (W, H), (0, 0, 0, 0)).save(os.path.join(OUT, "front.png"))
    for name, make in ANIMS.items():
        make().save(os.path.join(OUT, "anims", name))
    write_layout()
    if "--preview" in sys.argv:
        preview(back, sys.argv[sys.argv.index("--preview") + 1])


if __name__ == "__main__":
    main()
