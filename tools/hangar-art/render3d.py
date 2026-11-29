"""A tiny ray-caster for the hangar room (numpy), in the way 1990s games
like Raptor made their hangar screens: a 3D scene rendered once, then
reduced to a small palette with ordered dithering.

The camera stands at the open mouth of the hangar looking in (+z). Units
are metres; x to the right, y up, z into the hangar.
"""

import numpy as np

W, H = 640, 360
EYE = np.array([0.0, 4.0, 0.0])
HORIZON = 118.0
FOCAL = 300.0

XW = 11.0  # half width of the room
CH = 11.5  # ceiling height
ZB = 34.0  # back wall


def project(x, y, z):
    """World point to picture pixel."""
    return (W / 2 + FOCAL * x / z, HORIZON - FOCAL * (y - EYE[1]) / z)


def rays():
    px, py = np.meshgrid(np.arange(W) + 0.5, np.arange(H) + 0.5)
    d = np.stack([(px - W / 2) / FOCAL, (HORIZON - py) / FOCAL, np.ones_like(px)], -1)
    return d


class Hit:
    """Per-pixel results: distance, surface id, normal, point."""

    def __init__(self, d):
        self.d = d
        self.t = np.full(d.shape[:2], np.inf)
        self.sid = np.full(d.shape[:2], -1, np.int32)
        self.n = np.zeros(d.shape)

    def plane(self, sid, axis, value, normal):
        comp = self.d[..., axis]
        with np.errstate(divide="ignore", invalid="ignore"):
            t = (value - EYE[axis]) / comp
        ok = (t > 0) & (t < self.t)
        self._take(ok, t, sid, normal)

    def box(self, sid, lo, hi):
        lo, hi = np.array(lo, float), np.array(hi, float)
        with np.errstate(divide="ignore", invalid="ignore"):
            inv = 1.0 / self.d
            t0 = (lo - EYE) * inv
            t1 = (hi - EYE) * inv
        tmin = np.minimum(t0, t1)
        tmax = np.maximum(t0, t1)
        tn = np.nanmax(tmin, -1)
        tf = np.nanmin(tmax, -1)
        ok = (tn <= tf) & (tn > 0) & (tn < self.t)
        axis = np.nanargmax(tmin, -1)
        normal = np.zeros(self.d.shape)
        for a in range(3):
            m = axis == a
            normal[..., a][m] = -np.sign(self.d[..., a][m])
        self._take(ok, tn, sid, normal)

    def _take(self, ok, t, sid, normal):
        self.t = np.where(ok, t, self.t)
        self.sid = np.where(ok, sid, self.sid)
        normal = np.broadcast_to(np.asarray(normal, float), self.d.shape)
        self.n = np.where(ok[..., None], normal, self.n)

    def points(self):
        return EYE + self.d * self.t[..., None]


# --- palette and dithering --------------------------------------------------

BAYER4 = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16.0 - 0.47


def ramp(dark, light, n):
    dark, light = np.array(dark, float), np.array(light, float)
    return [tuple((dark + (light - dark) * i / (n - 1)).round().astype(int)) for i in range(n)]


def palette():
    p = []
    p += ramp((6, 7, 10), (200, 204, 212), 20)  # cool greys
    p += ramp((30, 26, 22), (190, 178, 160), 10)  # warm concrete
    p += ramp((10, 40, 44), (120, 240, 230), 8)  # teal
    p += ramp((40, 36, 90), (170, 170, 236), 6)  # SubSpace purple-blue
    p += ramp((60, 46, 6), (250, 214, 70), 6)  # hazard yellow
    p += ramp((60, 18, 8), (240, 120, 40), 5)  # orange / rust
    p += ramp((60, 8, 8), (250, 70, 60), 4)  # red lights
    p += ramp((6, 40, 14), (110, 250, 120), 5)  # screen green
    p += ramp((8, 24, 50), (110, 200, 250), 5)  # screen blue
    p += [(250, 250, 240), (255, 244, 200)]  # lamp whites
    return np.array(p, float)


def dither(rgb, pal):
    """Ordered (Bayer 4 x 4) dithering to the palette, the DOS way."""
    h, w, _ = rgb.shape
    thr = np.tile(BAYER4, (h // 4 + 1, w // 4 + 1))[:h, :w]
    jitter = rgb + thr[..., None] * 18.0
    flat = jitter.reshape(-1, 3)
    out = np.empty(flat.shape[0], np.int32)
    step = 40000
    for i in range(0, flat.shape[0], step):
        chunk = flat[i : i + step]
        dist = ((chunk[:, None, :] - pal[None, :, :]) ** 2).sum(-1)
        out[i : i + step] = dist.argmin(-1)
    return pal[out].reshape(h, w, 3).clip(0, 255).astype(np.uint8)
