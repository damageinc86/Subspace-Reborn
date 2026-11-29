#!/usr/bin/env python3
"""Draw the hangar ("Hangar 18") as DOS-era pixel art.

The room is built as a small 3D scene and rendered once (render3d.py), the
way Raptor and other 1990s games made their hangar screens, then reduced
to a small palette with ordered dithering. The camera stands at the open
mouth of the hangar looking in; ships leave down the screen toward you.

Writes into assets/hangar/:
  back.png     the room
  front.png    things standing in front of the ships (ladders)
  anims/*.png  moving parts (frames side by side)
  layout.txt   where ships, stations and moving parts sit (worked out
               from the 3D positions, so everything lines up)

    python3 tools/hangar-art/make_hangar.py [--preview out.png]

Needs Python 3 with Pillow and numpy. All art is new (Raptor's hangar
and other pixel art were loose references only). Any PNG may be repainted
by hand instead; the game uses whatever is there.
"""

import os
import random
import sys

import numpy as np
from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(__file__))
import render3d as r3  # noqa: E402

ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
OUT = os.path.join(ROOT, "assets", "hangar")
W, H = r3.W, r3.H
XW, CH, ZB = r3.XW, r3.CH, r3.ZB

# --- the scene --------------------------------------------------------------

# Parking spots: (ship index, x, z, roll frame, picture scale). Near row at
# z 12 (scale 2), far row at z 24 (scale 1): the same real size. Ships face
# the mouth of the hangar, ready to leave. The Nightwasp waits on the lift
# at the end of the runway.
NEAR, FAR = 12.0, 24.0
SPOTS = [
    (0, -4.1, NEAR, 102, 2),
    (1, -7.7, NEAR, 102, 2),
    (2, 4.1, NEAR, 98, 2),
    (3, 7.7, NEAR, 98, 2),
    (4, -4.9, FAR, 102, 1),
    (5, -8.4, FAR, 102, 1),
    (6, 4.9, FAR, 98, 1),
    (7, 8.4, FAR, 98, 1),
    (8, 0.0, 30.5, 100, 1),
]
RUNWAY = 2.3  # half width
SQUASH = 0.55  # ships seen from a little above: their height in the picture

# Stations on the side walls: (name, side, z0, z1, y0, y1), in arrow-key
# order (left wall near to far, then right wall far to near).
STATIONS = [
    ("Workshop", -1, 11.2, 16.8, 0.0, 4.4),
    ("Map Making", -1, 19.0, 23.4, 1.0, 4.4),
    ("Engineering", -1, 25.8, 30.4, 0.0, 4.2),
    ("Archive & Records", 1, 25.8, 30.4, 0.0, 4.2),
    ("Storage Depot", 1, 19.0, 23.4, 0.0, 4.4),
    ("Deployment", 1, 11.2, 16.8, 1.0, 4.4),
]
PILLARS = [10.4, 18.0, 24.9, 31.6]
LAMPS = [(sx * 5.6, 11.2, z) for z in (6.0, 12.0, 18.0, 24.0, 30.0) for sx in (-1, 1)]

# Surface ids.
FLOOR, CEIL, LWALL, RWALL, BACK = 0, 1, 2, 3, 4
PILLAR, CATWALK, RAIL, POD, GIRDER, STRUT, CRATE, LIFT = range(10, 18)


def scene_boxes():
    boxes = []
    for zc in PILLARS:
        boxes.append((PILLAR, (-XW, 0, zc - 0.5), (-XW + 0.9, CH, zc + 0.5)))
        boxes.append((PILLAR, (XW - 0.9, 0, zc - 0.5), (XW, CH, zc + 0.5)))
    for sx in (-1, 1):
        x0, x1 = sorted((sx * XW, sx * (XW - 1.7)))
        boxes.append((CATWALK, (x0, 5.5, 9.4), (x1, 5.8, ZB)))
        rx = sx * (XW - 1.65)
        r0, r1 = sorted((rx, rx + sx * 0.08))
        boxes.append((RAIL, (r0, 6.6, 9.4), (r1, 6.72, ZB)))
        for z in np.arange(10.0, ZB, 1.6):
            boxes.append((RAIL, (r0, 5.8, z), (r1, 6.6, z + 0.08)))
        # Control pods hanging at the back, like Raptor's.
        p0, p1 = sorted((sx * 2.6, sx * 8.2))
        boxes.append((POD, (p0, 7.2, 29.6), (p1, 9.9, ZB)))
        for x in (sx * 3.6, sx * 7.2):
            boxes.append((STRUT, (x - 0.12, 9.9, 31.5), (x + 0.12, CH, 31.8)))
    for z in (8.0, 16.0, 24.0):
        boxes.append((GIRDER, (-XW, 10.3, z - 0.25), (XW, CH, z + 0.25)))
    boxes.append((CRATE, (-10.9, 0, 8.8), (-9.2, 1.5, 9.8)))
    boxes.append((CRATE, (-10.8, 1.5, 8.9), (-9.6, 2.6, 9.7)))
    boxes.append((CRATE, (9.3, 0, 8.9), (10.9, 1.3, 9.9)))
    boxes.append((LIFT, (-2.0, 0, 29.0), (2.0, 0.18, 32.4)))
    return boxes


# --- textures ---------------------------------------------------------------


def frac(a):
    return a - np.floor(a)


def noise2(a, b):
    """Cheap repeatable per-cell noise in 0..1."""
    h = (np.floor(a).astype(np.int64) * 73856093) ^ (np.floor(b).astype(np.int64) * 19349663)
    return ((h * 2654435761) % 1000) / 1000.0


def col(c):
    return np.array(c, float)


def text_mask(text, glyph):
    """The words as a 2D array (True = paint), from the game's own font."""
    img = Image.new("L", (len(text) * 8, 12), 0)
    for i, ch in enumerate(text):
        img.paste(glyph(ch).split()[3], (i * 8, 0))
    return np.array(img) > 0


def paint_text(alb, m, x, z, mask, x0, x1, z0, z1, colour, strength):
    """Paint `mask` flat on the floor inside x0..x1, z0..z1 (read from the
    viewer: the top of the letters is the far edge)."""
    hh, ww = mask.shape
    inside = m & (x >= x0) & (x < x1) & (z >= z0) & (z < z1)
    gx = ((x - x0) / (x1 - x0) * ww).astype(int).clip(0, ww - 1)
    gy = ((z1 - z) / (z1 - z0) * hh).astype(int).clip(0, hh - 1)
    on = inside & mask[gy, gx]
    alb[on] = alb[on] * (1 - strength) + col(colour) * strength


def where(cond, a, b):
    return np.where(cond[..., None], a, b)


def hazard(u, v, period=0.7):
    return frac((u + v) / period) < 0.5


def shade_floor(m, p, alb, emi, glyph):
    x, z = p[..., 0], p[..., 2]
    base = col((92, 94, 100)) + (noise2(x / 2.0, z / 2.0) - 0.5)[..., None] * 14
    seam = (frac(x / 2.0) < 0.025) | (frac(z / 2.0) < 0.02)
    base = where(seam, col((58, 60, 66)), base)
    run = np.abs(x) < RUNWAY
    base = where(run, col((62, 64, 70)) + (noise2(x * 3, z * 3) - 0.5)[..., None] * 6, base)
    dash = (np.abs(x) < 0.09) & (frac(z / 3.0) < 0.5) & (z > 3)
    base = where(dash, col((196, 196, 186)), base)
    edge = (np.abs(x) >= RUNWAY) & (np.abs(x) < RUNWAY + 0.32)
    stripe = hazard(np.abs(x), z, 0.9)
    base = where(edge & stripe, col((214, 176, 44)), base)
    base = where(edge & ~stripe, col((32, 32, 34)), base)
    teal = (np.abs(np.abs(x) - (RUNWAY + 0.75)) < 0.07) & (z > 4) & (z < 29)
    base = where(teal, col((60, 190, 180)), base)
    emi += where(m & teal, col((10, 40, 38)), 0)
    alb[m] = base[m]
    # Parking boxes and numbers.
    for n, (ship, sx, sz, frame, scale) in enumerate(SPOTS):
        x0, x1, z0, z1 = sx - 1.7, sx + 1.7, sz - 1.4, sz + 1.6
        ring = m & (x > x0) & (x < x1) & (z > z0) & (z < z1)
        inner = (x > x0 + 0.1) & (x < x1 - 0.1) & (z > z0 + 0.09) & (z < z1 - 0.09)
        alb[ring & ~inner] = col((176, 150, 60))
        num = text_mask(str(n + 1), glyph)
        paint_text(alb, m, x, z, num, x0 + 0.15, x0 + 0.65, z0 - 0.9, z0 - 0.1, (176, 150, 60), 0.9)
    # SELECT SHIP WHEN READY, painted faintly on the runway near you.
    paint_text(alb, m, x, z, text_mask("SELECT SHIP", glyph), -2.0, 2.0, 7.5, 8.9, (210, 214, 190), 0.38)
    paint_text(alb, m, x, z, text_mask("WHEN READY", glyph), -1.85, 1.85, 5.6, 7.0, (210, 214, 190), 0.38)


def wall_panels(u, v):
    """Grey wall panels with bevelled edges (u along, v up)."""
    base = col((98, 100, 108)) + (noise2(u / 2.0, v / 1.6) - 0.5)[..., None] * 10
    fu, fv = frac(u / 2.0), frac(v / 1.6)
    base = where(fv > 0.94, base * 1.25, base)
    base = where(fv < 0.05, base * 0.62, base)
    base = where(fu < 0.025, base * 0.55, base)
    base = where(fu > 0.975, base * 1.2, base)
    base = where((v > 6.0) & (frac(u / 1.0) < 0.12), base * 0.7, base)
    base = where(v < 0.55, col((46, 48, 54)), base)
    hz = (v >= 0.55) & (v < 0.8)
    base = where(hz & hazard(u, v), col((206, 170, 42)), base)
    base = where(hz & ~hazard(u, v), col((30, 30, 32)), base)
    return base


def rect(u, v, u0, u1, v0, v1):
    return (u >= u0) & (u < u1) & (v >= v0) & (v < v1)


def shade_side(m, p, alb, emi, side):
    u, v = p[..., 2], p[..., 1]
    base = wall_panels(u, v)
    trim = (v > 2.95) & (v < 3.1)
    base = where(trim, col((70, 200, 200)), base)
    emi += where(m & trim, col((30, 90, 90)), 0)
    base = where((v > 9.6) & (v < 10.0), col((74, 74, 140)), base)
    for name, s, z0, z1, y0, y1 in STATIONS:
        if s != side:
            continue
        f = rect(u, v, z0, z1, y0, y1)
        frame = f & ~rect(u, v, z0 + 0.22, z1 - 0.22, y0 + (0.0 if y0 == 0 else 0.22), y1 - 0.22)
        inside = f & ~frame
        base = where(frame, col((64, 66, 72)), base)
        if name == "Workshop":
            depth = (v - y0) / (y1 - y0)
            warm = col((150, 112, 62)) * (0.55 + 0.45 * depth)[..., None]
            warm = where(frac(v / 0.9) < 0.07, col((70, 52, 30)), warm)
            warm = where((frac(u / 0.6) < 0.08) & (frac(v / 0.9) > 0.55), col((40, 36, 32)), warm)
            warm = where((v < 1.1) & (v > 0.9), col((90, 70, 44)), warm)
            base = where(inside, warm, base)
            emi += where(m & inside, col((40, 28, 12)), 0)
            top = rect(u, v, z0, z1, y1, y1 + 0.3)
            base = where(top & hazard(u, v), col((206, 170, 42)), base)
            base = where(top & ~hazard(u, v), col((30, 30, 32)), base)
        elif name == "Map Making":
            grid = (frac(u / 0.45) < 0.1) | (frac(v / 0.45) < 0.12)
            scr = where(grid, col((70, 230, 90)), col((14, 60, 24)))
            blip = rect(u, v, 20.6, 20.9, 2.6, 2.9) | rect(u, v, 22.1, 22.35, 1.9, 2.15)
            scr = where(blip, col((240, 240, 120)), scr)
            base = where(inside, scr, base)
            emi += where(m & inside, scr * 0.55, 0)
            base = where(rect(u, v, z0 - 0.3, z1 + 0.3, 0.75, 1.0), col((80, 82, 90)), base)
        elif name == "Engineering":
            door = where(frac(u / 0.5) < 0.12, col((70, 66, 60)), col((112, 104, 92)))
            win = rect(u, v, 27.4, 28.8, 2.6, 3.4)
            door = where(win, col((240, 140, 50)), door)
            emi += where(m & inside & win, col((90, 40, 10)), 0)
            base = where(inside, door, base)
            base = where(frame, col((150, 70, 30)), base)
        elif name == "Archive & Records":
            strip = frac(v / 0.6) < 0.1
            door = where(strip, col((150, 150, 230)), col((60, 60, 110)))
            emi += where(m & inside & strip, col((30, 30, 70)), 0)
            base = where(inside, door, base)
        elif name == "Storage Depot":
            door = where(frac(v / 0.28) < 0.2, col((78, 80, 86)), col((126, 128, 134)))
            base = where(inside, door, base)
            base = where(rect(u, v, z0, z1, y1 - 0.22, y1), col((206, 170, 42)), base)
        elif name == "Deployment":
            bars = (frac(v / 0.42) < 0.3) & (frac(u / 1.7) > 0.12)
            scr = where(bars, col((90, 190, 250)), col((10, 26, 54)))
            scr = where(rect(u, v, 12.0, 12.6, 3.7, 4.1), col((240, 70, 50)), scr)
            base = where(inside, scr, base)
            emi += where(m & inside, scr * 0.5, 0)
            base = where(rect(u, v, z0 - 0.3, z1 + 0.3, 0.75, 1.0), col((80, 82, 90)), base)
    alb[m] = base[m]


def shade_back(m, p, alb, emi):
    u, v = p[..., 0], p[..., 1]
    base = wall_panels(u + 50, v)
    door = rect(u, v, -4.4, 4.4, 0, 6.4)
    inner = rect(u, v, -4.1, 4.1, 0, 6.1)
    d = where(frac((u + 4.1) / 0.55) < 0.1, col((70, 72, 78)), col((120, 122, 128)))
    stripe = (v > 2.9) & (v < 3.3)
    d = where(stripe, col((60, 200, 190)), d)
    d = where(np.abs(u) < 0.06, col((30, 30, 34)), d)
    base = where(inner, d, base)
    fr = door & ~inner
    base = where(fr & hazard(u, v), col((214, 176, 44)), base)
    base = where(fr & ~hazard(u, v), col((30, 30, 32)), base)
    emi += where(m & inner & stripe, col((20, 70, 66)), 0)
    base = where(rect(u, v, -2.2, 2.2, 6.8, 7.6), col((40, 40, 70)), base)
    alb[m] = base[m]


def shade_ceiling(m, p, alb, emi):
    x, z = p[..., 0], p[..., 2]
    base = col((34, 36, 42)) + np.zeros(p.shape)
    base = where(np.abs(frac(x / 5.5 + 0.5) - 0.5) < 0.03, col((70, 72, 80)), base)
    base = where(np.abs(frac(z / 2.0) - frac(x / 2.0)) < 0.05, col((52, 54, 60)), base)
    for lx, ly, lz in LAMPS:
        r2 = (x - lx) ** 2 + ((z - lz) * 0.9) ** 2
        base = where(r2 < 0.62 ** 2, col((90, 92, 100)), base)
        disc = r2 < 0.45 ** 2
        base = where(disc, col((255, 250, 230)), base)
        emi += where(m & disc, col((255, 250, 230)), 0)
    alb[m] = base[m]


def shade_box(m, p, n, alb, emi, kind):
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    if kind == PILLAR:
        base = col((128, 120, 108)) + (noise2(y / 2.5, z) - 0.5)[..., None] * 10
        base = where(frac(y / 2.5) < 0.05, base * 0.6, base)
        base = where(frac(y / 2.5) > 0.95, base * 1.2, base)
        base = where(y < 0.7, col((70, 66, 60)), base)
    elif kind == CATWALK:
        base = where(frac(z / 0.25) < 0.3, col((56, 58, 64)), col((96, 98, 104)))
        base = where(y < 5.56, col((214, 176, 44)), base)
    elif kind == RAIL:
        base = col((150, 152, 160)) + np.zeros(p.shape)
    elif kind == POD:
        base = col((132, 124, 110)) + (noise2(x, y * 2) - 0.5)[..., None] * 8
        front = n[..., 2] < -0.5
        glass = front & (y > 7.9) & (y < 9.4) & (frac(x / 1.4) > 0.08)
        lit = col((70, 110, 150)) + ((y - 7.9) / 1.5)[..., None] * col((40, 50, 60))
        head = glass & (y < 8.4) & (frac(x / 1.4) > 0.4) & (frac(x / 1.4) < 0.6)
        lit = where(head, col((30, 34, 44)), lit)
        base = where(glass, lit, base)
        emi += where(m & glass, col((30, 50, 70)), 0)
        base = where((frac(y / 0.9) < 0.06) & ~glass, base * 0.65, base)
        under = n[..., 1] < -0.5
        lamp = under & (frac(x / 1.8) < 0.25) & (frac(z / 1.4) < 0.3)
        base = where(lamp, col((250, 240, 200)), base)
        emi += where(m & lamp, col((200, 190, 150)), 0)
    elif kind == GIRDER:
        tri = np.abs(frac(x / 1.2) * 2 - 1) * 0.9 + 10.3
        hole = (y > 10.45) & (y < 11.35) & (np.abs(y - tri) > 0.12) & (frac(x / 1.2) > 0.05)
        base = where(hole, col((26, 28, 34)), col((92, 94, 104)))
    elif kind == STRUT:
        base = col((80, 82, 90)) + np.zeros(p.shape)
    elif kind == CRATE:
        base = col((96, 112, 84)) + np.zeros(p.shape)
        e = (frac(y / 0.5) < 0.1) | (frac((x + z) / 0.55) < 0.08)
        base = where(e, col((60, 72, 52)), base)
        lbl = (frac(y) > 0.4) & (frac(y) < 0.6) & (frac((x + z) / 1.1) > 0.3) & (frac((x + z) / 1.1) < 0.6)
        base = where(lbl, col((214, 176, 44)), base)
    elif kind == LIFT:
        ring = np.maximum(np.abs(x) / 2.0, np.abs(z - 30.7) / 1.7) > 0.88
        hz = where(hazard(x, z, 0.6), col((214, 176, 44)), col((30, 30, 32)))
        base = where(ring, hz, col((80, 82, 90)) + np.zeros(p.shape))
    else:
        base = col((100, 100, 100)) + np.zeros(p.shape)
    alb[m] = base[m]


def light(p, n, sid):
    """Ambient + ceiling lamps (spot pools) + fill from the open mouth."""
    li = np.full(p.shape[:2], 0.30)
    li += 0.08 * n[..., 1].clip(0, 1)
    li += (n[..., 2] * -1).clip(0, 1) * 0.22 + 0.06
    for lx, ly, lz in LAMPS:
        v = np.array([lx, ly, lz]) - p
        d2 = (v ** 2).sum(-1)
        lv = v / np.sqrt(d2)[..., None]
        cone = ((lv[..., 1] - 0.78) / 0.22).clip(0, 1) ** 1.6
        diff = (n * lv).sum(-1).clip(0, 1)
        li += 5.2 * cone * diff / (1.0 + d2 * 0.07)
    x, y = p[..., 0], p[..., 1]
    ao = np.ones(p.shape[:2])
    ao = np.where(sid == FLOOR, ((XW - np.abs(x)) / 1.6).clip(0.55, 1.0), ao)
    walls = (sid == LWALL) | (sid == RWALL) | (sid == BACK)
    ao = np.where(walls, (y / 1.2).clip(0.6, 1.0) * ((CH - y) / 1.5).clip(0.6, 1.0), ao)
    return li * ao


def render(glyph):
    d = r3.rays()
    hit = r3.Hit(d)
    hit.plane(FLOOR, 1, 0.0, (0, 1, 0))
    hit.plane(CEIL, 1, CH, (0, -1, 0))
    hit.plane(LWALL, 0, -XW, (1, 0, 0))
    hit.plane(RWALL, 0, XW, (-1, 0, 0))
    hit.plane(BACK, 2, ZB, (0, 0, -1))
    for kind, lo, hi in scene_boxes():
        hit.box(kind, lo, hi)
    p = hit.points()
    alb = np.zeros(p.shape)
    emi = np.zeros(p.shape)
    sid, n = hit.sid, hit.n
    shade_floor(sid == FLOOR, p, alb, emi, glyph)
    shade_side(sid == LWALL, p, alb, emi, -1)
    shade_side(sid == RWALL, p, alb, emi, 1)
    shade_back(sid == BACK, p, alb, emi)
    shade_ceiling(sid == CEIL, p, alb, emi)
    for kind in range(PILLAR, LIFT + 1):
        shade_box(sid == kind, p, n, alb, emi, kind)
    rgb = alb * light(p, n, sid)[..., None] + emi
    haze = (hit.t / 90.0).clip(0, 0.25)[..., None]
    rgb = rgb * (1 - haze) + col((26, 28, 36)) * haze
    yy, xx = np.mgrid[0:H, 0:W]
    glow = np.zeros(p.shape[:2])
    for lx, ly, lz in LAMPS:
        sx, sy = r3.project(lx, ly - 0.05, lz)
        glow += np.exp(-(((xx - sx) / 14) ** 2 + ((yy - sy) / 8) ** 2))
    rgb += glow[..., None] * col((70, 66, 50))
    return r3.dither(rgb.clip(0, 255), r3.palette())


# --- the game's own font (for painted signs) -------------------------------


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


# --- foreground: ladders against two near ships ----------------------------

STEEL = [(40, 42, 48), (96, 98, 106), (160, 162, 170), (210, 212, 220)]
YELLOW = [(60, 46, 6), (150, 118, 20), (214, 176, 44), (250, 214, 70)]


def ladder(img, x, top, bottom, lean):
    """A shaded flight ladder: two rails, rungs, a yellow platform."""
    d = ImageDraw.Draw(img)
    for off, shade in ((0, 1), (9, 2)):
        d.line([(x + off, top), (x + off - lean, bottom)], fill=STEEL[shade], width=2)
        d.line([(x + off + 1, top), (x + off + 1 - lean, bottom)], fill=STEEL[0])
    for y in range(top + 4, bottom - 1, 5):
        o = int(round(lean * (y - top) / (bottom - top)))
        d.line([(x - o + 1, y), (x + 9 - o, y)], fill=STEEL[3])
        d.line([(x - o + 1, y + 1), (x + 9 - o, y + 1)], fill=STEEL[0])
    d.rectangle([x - 2, top - 3, x + 12, top], fill=YELLOW[2], outline=YELLOW[0])
    d.line([(x - 2, top - 3), (x + 12, top - 3)], fill=YELLOW[3])


def draw_front():
    img = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    for ship, x, z, frame, scale in SPOTS:
        sx, sy = r3.project(x, 0, z - 0.2)
        if ship == 0:
            ladder(img, int(sx) + 34, int(sy) - 30, int(sy) + 2, -5)
        if ship == 3:
            ladder(img, int(sx) - 46, int(sy) - 30, int(sy) + 2, 5)
    return img


# --- moving parts -----------------------------------------------------------

OUTLINE = (16, 16, 20)


def sheet(frames, fw, fh):
    return Image.new("RGBA", (fw * frames, fh), (0, 0, 0, 0))


def person(img, ox, oy, pose, suit, helmet=(214, 176, 44), tool=None):
    """A 12 x 24 crew member, shaded, with a dark outline (pose 0-3)."""
    d = ImageDraw.Draw(img)
    s0, s1, s2 = suit
    step = [0, 1, 0, -1][pose % 4]
    d.rectangle([ox + 3 + step, oy + 16, ox + 5 + step, oy + 22], fill=s0)
    d.rectangle([ox + 6 - step, oy + 16, ox + 8 - step, oy + 22], fill=s0)
    d.rectangle([ox + 2 + step, oy + 22, ox + 5 + step, oy + 23], fill=OUTLINE)
    d.rectangle([ox + 6 - step, oy + 22, ox + 9 - step, oy + 23], fill=OUTLINE)
    d.rectangle([ox + 2, oy + 7, ox + 9, oy + 16], fill=s1, outline=OUTLINE)
    d.line([(ox + 3, oy + 8), (ox + 3, oy + 15)], fill=s2)
    d.rectangle([ox + 3, oy + 13, ox + 8, oy + 13], fill=(30, 30, 30))
    d.rectangle([ox + 3, oy + 2, ox + 8, oy + 7], fill=(200, 158, 120), outline=OUTLINE)
    d.rectangle([ox + 3, oy + 1, ox + 8, oy + 3], fill=helmet, outline=OUTLINE)
    d.point((ox + 6, oy + 5), fill=OUTLINE)
    d.line([(ox + 1, oy + 8), (ox + 1, oy + 14)], fill=s0)
    if pose in (1, 2):
        d.line([(ox + 10, oy + 8), (ox + 11, oy + 3)], fill=s0)
        hand = (ox + 11, oy + 2)
    else:
        d.line([(ox + 10, oy + 8), (ox + 10, oy + 14)], fill=s0)
        hand = (ox + 10, oy + 15)
    if tool == "wrench":
        d.line([hand, (hand[0], hand[1] - 3)], fill=STEEL[3])
        d.point((hand[0] - 1, hand[1] - 3), fill=STEEL[3])


BLUE_SUIT = ((24, 50, 96), (44, 84, 150), (90, 140, 210))
ORANGE_SUIT = ((96, 40, 8), (190, 90, 30), (240, 150, 70))
RED_SUIT = ((90, 16, 16), (160, 40, 36), (220, 90, 80))


def anim_mechanic():
    s = sheet(4, 12, 24)
    for f, pose in enumerate([3, 1, 2, 1]):
        person(s, f * 12, 0, pose, BLUE_SUIT, tool="wrench")
    return s


def anim_pilot():
    s = sheet(4, 12, 24)
    for f in range(4):
        person(s, f * 12, 0, f, RED_SUIT, helmet=(220, 220, 226))
    return s


def anim_welder():
    """A kneeling welder with a mask and torch."""
    s = sheet(2, 16, 16)
    d = ImageDraw.Draw(s)
    for f in range(2):
        o = f * 16
        d.rectangle([o + 3, 1, o + 8, 6], fill=(70, 72, 80), outline=OUTLINE)
        d.rectangle([o + 5, 3, o + 8, 4], fill=(40, 120, 60))
        d.rectangle([o + 2, 7, o + 10, 12], fill=ORANGE_SUIT[1], outline=OUTLINE)
        d.line([(o + 3, 8), (o + 3, 11)], fill=ORANGE_SUIT[2])
        d.rectangle([o + 2, 12, o + 11, 15], fill=ORANGE_SUIT[0], outline=OUTLINE)
        d.line([(o + 10, 9), (o + 15, 7 - f)], fill=STEEL[2])
        d.point((o + 15, 6 - f), fill=(255, 250, 200))
    return s


def anim_sparks():
    s = sheet(4, 14, 14)
    rnd = random.Random(7)
    for f in range(4):
        for _ in range([10, 14, 8, 3][f]):
            a = rnd.uniform(0, 6.283)
            rr = rnd.uniform(1, 6)
            x = min(max(int(7 + rr * np.cos(a)), 0), 13)
            y = min(max(int(7 + rr * np.sin(a) * 0.8), 0), 13)
            c = rnd.choice([(255, 244, 200), (255, 210, 80), (255, 255, 255), (120, 230, 255)])
            s.putpixel((f * 14 + x, y), c + (255,))
        if f < 3:
            s.putpixel((f * 14 + 7, 7), (255, 255, 255, 255))
    return s


def anim_cart():
    """A cargo robot with a lit eye and crates on its back."""
    s = sheet(2, 28, 18)
    d = ImageDraw.Draw(s)
    for f in range(2):
        o = f * 28
        d.rectangle([o + 2, 7, o + 25, 13], fill=(120, 122, 130), outline=OUTLINE)
        d.line([(o + 3, 8), (o + 24, 8)], fill=STEEL[3])
        d.rectangle([o + 4, 1, o + 12, 7], fill=(96, 112, 84), outline=OUTLINE)
        d.rectangle([o + 13, 3, o + 19, 7], fill=YELLOW[2], outline=OUTLINE)
        d.rectangle([o + 21, 5, o + 25, 8], fill=(40, 42, 48), outline=OUTLINE)
        d.point((o + 24, 6), fill=(80, 250, 120) if f == 0 else (20, 90, 40))
        for wx in (o + 4, o + 19):
            d.ellipse([wx, 12, wx + 5, 17], fill=(30, 30, 34), outline=OUTLINE)
            d.point((wx + 2 + f, 14), fill=STEEL[2])
    return s


def anim_drone():
    s = sheet(4, 16, 12)
    d = ImageDraw.Draw(s)
    for f in range(4):
        o = f * 16
        b = f % 2
        d.ellipse([o + 3, 3 + b, o + 12, 9 + b], fill=(140, 142, 150), outline=OUTLINE)
        d.line([(o + 5, 4 + b), (o + 10, 4 + b)], fill=STEEL[3])
        d.point((o + 8, 6 + b), fill=(250, 70, 60) if f % 2 == 0 else (90, 20, 10))
        d.line([(o + 0, 2 + b), (o + 4, 3 + b)], fill=STEEL[2])
        d.line([(o + 11, 3 + b), (o + 15, 2 + b)], fill=STEEL[2])
        d.point((o + 8, 10 + b), fill=(120, 230, 255))
    return s


def anim_door_light():
    s = sheet(2, 5, 5)
    d = ImageDraw.Draw(s)
    d.ellipse([0, 0, 4, 4], fill=(250, 70, 60))
    d.point((1, 1), fill=(255, 200, 180))
    d.ellipse([5, 0, 9, 4], fill=(80, 16, 12))
    return s


def anim_screen():
    """A scan line sweeping over the map screen."""
    s = sheet(8, 30, 3)
    for f in range(8):
        for y in range(3):
            s.putpixel((f * 30 + f * 4, y), (180, 255, 180, 220))
            s.putpixel((f * 30 + f * 4 + 1, y), (110, 250, 120, 150))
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


# --- layout -----------------------------------------------------------------


def pt(x, y, z, dy=0):
    sx, sy = r3.project(x, y, z)
    return f"{int(round(sx))},{int(round(sy)) + dy}"


def write_layout():
    lines = [
        "# Hangar layout: where everything sits in the 640 x 360 picture.",
        "# Written by tools/hangar-art/make_hangar.py from the 3D scene.",
        "# Ships: 0 Warbird, 1 Javelin, 2 Spider, 3 Leviathan, 4 Terrier,",
        "# 5 Weasel, 6 Lancaster, 7 Shark, 8 Nightwasp.",
        "",
        "# The runway: from below the screen (where ships leave and arrive)",
        "# up to the parking rows.",
        "door 320 400",
        f"runway 320,400 {pt(0, 0, 18.0)}",
        "",
    ]
    # A spot's y is where the ship touches the floor (the middle of its
    # parking box); the game draws the ship standing on that point.
    for ship, x, z, frame, scale in SPOTS:
        sx, sy = r3.project(x, 0, z - 0.2)
        lines.append(f"spot {ship} {int(round(sx))} {int(round(sy))} {frame} {scale}")
    lines.append("")
    for name, side, z0, z1, y0, y1 in STATIONS:
        xw = side * XW
        pts = [r3.project(xw, y, z) for y in (y0, y1) for z in (z0, z1)]
        xs = [q[0] for q in pts]
        ys = [q[1] for q in pts]
        x0, x1, ya, yb = int(min(xs)), int(max(xs)), int(min(ys)), int(max(ys))
        lines.append(f'station "{name}" {x0} {ya} {x1 - x0} {yb - ya} {(x0 + x1) // 2} {ya - 4}')
    lines.append("")
    dl = r3.project(-4.4, 6.6, ZB)
    dr = r3.project(4.4, 6.6, ZB)
    lines += [
        f"anim door_light.png 5 5 2 50 {int(dl[0])},{int(dl[1])}",
        f"anim door_light.png 5 5 2 50 {int(dr[0])},{int(dr[1])}",
        f"anim welder.png 16 16 2 20 {pt(-2.4, 0, NEAR, -8)}",
        f"anim sparks.png 14 14 4 6 {pt(-2.2, 0.9, NEAR)}",
        f"anim mechanic.png 12 24 4 25 {pt(6.2, 0, FAR, -12)}",
        f"anim pilot.png 12 24 4 20 {pt(-8.6, 0, 28.0, -12)} {pt(-5.0, 0, 28.0, -12)}",
        f"anim drone.png 16 12 4 12 {pt(-8.4, 3.2, FAR)} {pt(-8.4, 3.6, FAR)}",
        f"anim cart.png 28 18 2 15 {pt(-8.4, 0, 8.6, -9)} {pt(8.4, 0, 8.6, -9)}",
        f"anim screen.png 30 3 8 10 {pt(-XW, 2.6, 21.2)}",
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


def preview(back, front, path):
    """The picture as the game composes it (first frames), at 2x."""
    img = back.copy()
    gfx = os.path.join(ROOT, "assets", "graphics")
    rolls = ["wb", "jv", "sp", "lv", "te", "we", "nw", "sh"]
    spots, anims = read_layout()
    ships = Image.open(os.path.join(gfx, "ships.bm2")).convert("RGB")
    wasp = Image.open(os.path.join(gfx, "nightwasp.png")).convert("RGB")
    for ship, x, y, frame, scale in sorted(spots, key=lambda s: s[2]):
        src = wasp.crop((0, 72, 36, 108)) if ship == 8 else ships.crop(
            (0, (ship * 4 + 2) * 36, 36, (ship * 4 + 2) * 36 + 36)
        )
        a = np.array(src.convert("RGBA"))
        a[..., 3] = np.where(a[..., :3].sum(-1) > 0, 255, 0)
        w, h = 36 * scale, int(round(36 * scale * SQUASH))
        pic = Image.fromarray(a).resize((w, h), Image.NEAREST)
        sh = np.array(pic)
        sh[..., :3] = 0
        sh[..., 3] = (sh[..., 3] > 0) * 110
        img.alpha_composite(Image.fromarray(sh).resize((w, max(2, h // 2)), Image.NEAREST), (x - w // 2, y - h // 4))
        dark = np.array(pic)
        dark[..., :3] = (dark[..., :3] * 0.35).astype(np.uint8)
        dark = Image.fromarray(dark)
        lift = 3 * scale
        for k in range(2 * scale, 0, -1):
            img.alpha_composite(dark, (x - w // 2, y - h - lift + k))
        img.alpha_composite(pic, (x - w // 2, y - h - lift))
    for name, fw, fh, pts in anims:
        s = Image.open(os.path.join(OUT, "anims", name))
        fr = s.crop((0, 0, fw, fh))
        img.paste(fr, (pts[0][0] - fw // 2, pts[0][1] - fh // 2), fr)
    img.alpha_composite(front)
    img.resize((W * 2, H * 2), Image.NEAREST).save(path)


def main():
    os.makedirs(os.path.join(OUT, "anims"), exist_ok=True)
    glyph = tallfont_glyphs()
    back = Image.fromarray(render(glyph)).convert("RGBA")
    back.save(os.path.join(OUT, "back.png"))
    front = draw_front()
    front.save(os.path.join(OUT, "front.png"))
    for name, make in ANIMS.items():
        make().save(os.path.join(OUT, "anims", name))
    write_layout()
    if "--preview" in sys.argv:
        preview(back, front, sys.argv[sys.argv.index("--preview") + 1])


if __name__ == "__main__":
    main()
