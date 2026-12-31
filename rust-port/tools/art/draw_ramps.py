"""The launch ramp: packed snow (retraced from the pack's silhouettes) on a solid block of ice.

Ramp space: (0, 0) is `ramp._x, ramp._y`, the edge the player drops over. The slab hangs above it
at `y = test_upg_length`, so the cliff between the two is filled with the tiles below.
"""
import json
import math
from pathlib import Path

from artkit import *

TRACED = json.loads((Path(__file__).parent / "traced.json").read_text())
ICE = "#bcd9e5"
ICE_EDGE = "#8fb2c1"
# RAMP_JUMP_ANGLE per slider position, L139-150 of bonusShop_rampAngle.as
LIP_ANGLES = {1: -40.0}
for f in range(2, 103, 2):
    slider = min(114, (f - 1) * 114 / 101 + 2)
    LIP_ANGLES[f] = max(-58.0, min(40.0, -156 * math.log(1 - .00415 * slider) - 60))


def snow(d, box, seed=1, end="#f3f3f8"):
    x0, y0, x1, y1 = box
    fill = lin((0, "#f3f3f8"), (.25, "#ffffff"), (.8, "#f6f6fb"), (1, end), box=(x0, y0, x1, y0 + (y1 - y0) * .6))
    return rough(path(d, fill, "#aeb0bc", .8), freq=.05, amount=.27, seed=seed)


def facets(x0, y0, x1, y1, seed, step=150, wrap=None):
    """Soft slanted sheets and hairline cracks inside the ice."""
    r = rng(seed)
    out = ""
    k = max(3, int((x1 - x0) * (y1 - y0) / step ** 2 * 3))
    for i in range(k):
        cx, cy = r.uniform(x0, x1), r.uniform(y0, y1)
        w, h, lean = r.uniform(18, 60), r.uniform(50, 105), r.uniform(18, 40)
        shape = [(-w / 2 + lean, -h / 2), (w / 2 + lean, -h / 2 + r.uniform(-9, 9)), (w / 2 - lean + r.uniform(-9, 9), h / 2), (-w / 2 - lean, h / 2)]
        white = r.random() < .55
        ang = r.uniform(.9, 2.4)
        crack = [(0, 0)]
        for _ in range(r.randint(3, 5)):
            ang += r.uniform(-.8, .8)
            s = r.uniform(5, 15)
            crack.append((crack[-1][0] + s * math.cos(ang), crack[-1][1] + s * math.sin(ang)))
        fade = lin((0, "#fff" if white else "#86b5c8", .2 if white else .15), (1, "#fff" if white else "#86b5c8", 0), a=r.choice((60, 120, 250)))
        part = poly(shape, fade, None)
        if i % 4 == 1:
            part += line(crack, "#7fa9ba", .9, opacity=.5) + line([(x + 1, y + .9) for x, y in crack], "#fff", .8, opacity=.55)
        for dx in ((0,) if not wrap else (-wrap, 0, wrap)):
            for dy in ((0,) if not wrap else (-wrap, 0, wrap)):
                out += at(cx + dx, cy + dy, part)
    return out


# The sliding surface, as `RampProfile::surface` in crates/core/src/flight/ramp.rs computes it, so
# that the sleigh runs on the drawn snow. Ramp space is relative to `ramp._x, ramp._y`.
FALL_W, FALL_CURVE, LIP_W = 638, (300, 172), 320
SLOPES = [(286, 162), (360, 187), (454, 219), (562, 258), (711, 309), (874, 364), (1054, 427), (1255, 493), (1480, 574), (1728, 657)]


def quarter(cx, cy, w, h, a0, a1, step=7):
    """Points on an ellipse quadrant, evenly spaced along it."""
    k = max(8, int((w + h) * .8 / step))
    return [(cx + w * math.cos(math.radians(a0 + (a1 - a0) * i / k)), cy + h * math.sin(math.radians(a0 + (a1 - a0) * i / k))) for i in range(k + 1)]


def resample(line_, step):
    out, left = [line_[0]], step
    for (x0, y0), (x1, y1) in zip(line_, line_[1:]):
        d, at_ = math.hypot(x1 - x0, y1 - y0), 0
        while d - at_ >= left:
            at_ += left
            out.append((x0 + (x1 - x0) * at_ / d, y0 + (y1 - y0) * at_ / d))
            left = step
        left -= d - at_
    return out + [line_[-1]]


def snowpack(surface, thick, seed, start=None, end=None, big=.2):
    """Closed outline of packed snow on a surface: lumpy on top, lobes and a few icicles below.

    `thick(t)` is the thickness along the surface, t from 0 to 1. The first and last points of the
    outline can be fixed so that neighbouring pieces join.
    """
    r = rng(seed)
    top = resample(surface, 21)
    k = len(top) - 1
    normals = []
    for i in range(k + 1):
        (x0, y0), (x1, y1) = top[max(0, i - 1)], top[min(k, i + 1)]
        d = math.hypot(x1 - x0, y1 - y0) or 1
        normals.append((-(y1 - y0) / d, (x1 - x0) / d))
    up = [(x - nx * r.uniform(-2, 1.5), y - ny * r.uniform(-2, 1.5)) for (x, y), (nx, ny) in zip(top, normals)]
    up[0], up[-1] = top[0], top[-1]
    under, i = [], k
    while i > 0:
        w = r.choice((1, 2, 2, 3))
        (x, y), (nx, ny) = top[i], normals[i]
        t = thick(i / k) * r.uniform(.8, 1.2)
        if end and i > k * .9:
            under.append((x + nx * t, y + ny * t))
            i -= 1
            continue
        drop = r.uniform(26, 62) * abs(ny) if r.random() < big else r.uniform(3, 12) * w ** .7
        under.append((x + nx * t * .82, y + ny * t * .82))
        j = max(0, i - w)
        mx, my = (top[i][0] + top[j][0]) / 2, (top[i][1] + top[j][1]) / 2
        sp = 3.4 if drop > 26 else 5 * w
        under += [(mx + nx * t + sp, my + ny * t + drop * .35), (mx + nx * t, my + ny * t + drop), (mx + nx * t - sp, my + ny * t + drop * .4)]
        i = j
    under.append((top[0][0] + normals[0][0] * thick(0), top[0][1] + normals[0][1] * thick(0)))
    cap = [end] if end else []
    return smooth_d(up, False) + "L" + smooth_d(cap + under + ([start] if start else []), False, .42)[1:] + "Z"


# --- slab above the drop -----------------------------------------------------------------------


def slab():
    w, h = FALL_CURVE
    surface = [(x, -h) for x in range(-FALL_W, -w, 20)] + quarter(-w, 0, w, h, -90, 0)
    under = [(x - 14 * (x > -w) * (x + w) / w, y + 18) for x, y in surface]
    body = poly_d(under + [(-14, 200), (-FALL_W, 200)])
    ice = path(body, ICE, None) + clip(body, facets(-FALL_W, -h, -14, 200, 7), rect(-32, -120, 18, 330, "#fff", None, opacity=.35))
    d = snowpack(surface, lambda t: 44 - 14 * t + 16 * math.sin(math.pi * t) ** 2, 4, end=(-22, 12))
    return ice + snow(d, (-FALL_W, -h - 4, 0, 20), 4, "#f3f3f8")


asset("ramps/slab.png", FALL_W + 14, 384, clip(f"M{-FALL_W} -999H99V999H{-FALL_W}Z", slab()),
      "flat top of the ramp, drawn at y = test_upg_length (`wall_top`); ice below it continues with ice-tile",
      anchor=(FALL_W, 184), layout={"ice_right": -14, "ice_bottom": 200})

# --- curve per length level --------------------------------------------------------------------


def curve_piece(level, w, h):
    surface = quarter(w, 0, w, h, 180, 90) + [(w + 16, h)]
    right, bottom = w + 56, h + 144
    d = poly_d([(-56, 0), (-14, 0)] + [(x - 4, y + 22) for x, y in surface] + [(right, h + 22), (right, bottom), (-56, bottom)])
    ice = path(d, ICE, None) + clip(d, facets(-56, 0, right, bottom, 20 + level), rect(right - 14, h, 14, 200, "#fff", None, opacity=.45),
                                    rect(right - 3, h, 3, 200, ICE_EDGE, None))
    pack = snowpack(surface, lambda t: 34 + 12 * math.sin(math.pi * min(1, t * 1.2)) ** 2, level, start=(-34, 6))
    art = ice + snow(pack, (-40, 0, w, h + 60), level)
    asset(f"ramps/curve-{level:02d}.png", w + 128, h + 168, art,
          f"curve of the ramp for length level {'0 and 1' if level == 1 else level}, at ramp._x, ramp._y; its flat end lies under the lip",
          anchor=(68, 20), scale=2 if level < 9 else 1.5,
          layout={"lip_at": [w, h], "end_x": w + LIP_W, "ice_left": -56, "ice_right": right, "ice_bottom": bottom})


for lv, size in enumerate(SLOPES, 1):
    curve_piece(lv, *size)

# --- take-off lip per slider position ----------------------------------------------------------


def lip(angle):
    bend = 190 + max(0, abs(angle) - 40) * 5 / 3
    top = lambda x: max(0, x - LIP_W + bend) ** 2 / (2 * bend) * math.tan(math.radians(angle))
    surface = [(x, top(x)) for x in range(0, LIP_W + 1, 8)]
    tip = top(LIP_W)
    pack = snowpack(surface, lambda t: 40 - 26 * t ** 2, 12, end=(LIP_W - 3, tip + 13), big=.12)
    below = [(296, top(296) + 16), (280, top(280) + 48), (226, max(top(226), -45) + 78), (150, 112), (54, 144)]
    d_ice = poly_d([(-3, 22)] + [(x, top(x) + 20) for x in range(40, 290, 40)] + below[:1])[:-1] + "L" + smooth_d(below, False)[1:] + "L-3 144Z"
    ice = path(d_ice, ICE, None) + clip(d_ice, facets(-4, tip - 20, LIP_W, 160, 31, 120)) + curve(below[1:], ICE_EDGE, 1.8)
    return ice + snow(pack, (0, min(0, tip), LIP_W, 60), 12), tip


def lip_asset(frame, angle):
    art, tip = lip(angle)
    up, down = max(0, -tip) + 10, max(146, tip + 40)
    asset(f"ramps/lip-{frame:03d}.png", LIP_W + 14, math.ceil(up + down), clip("M0 -900H400V900H0Z", art),
          f"take-off lip for RAMP_JUMP_ANGLE {angle:.1f}, placed at the curve's layout.lip_at; " + ("the stock lip" if frame == 1 else "ramp angle tool frame"),
          anchor=(0, math.ceil(up)), scale=2 if frame == 1 else 1.5, layout={"angle": round(angle, 2), "tip": [LIP_W, round(tip, 1)]})


for f, angle in LIP_ANGLES.items():
    lip_asset(f, angle)

# --- fillers -----------------------------------------------------------------------------------

asset("ramps/ice-tile.png", 512, 512, rect(0, 0, 512, 512, ICE, None) + facets(0, 0, 512, 512, 3, 150, wrap=512),
      "seamless ice for the block under the ramp, down to the ground and off the left side")
asset("ramps/ice-edge.png", 12, 256, rect(-12, 0, 12, 256, ICE, None) + rect(-12, 0, 10, 256, "#fff", None, opacity=.45) + rect(-2, 0, 2, 256, ICE_EDGE, None),
      "right edge of the ice block, tiles vertically", anchor=(12, 0))


def cliff_snow():
    r = rng(8)
    ys = [i * 32 for i in range(8)]
    rx = [r.uniform(-3, 3) for _ in ys]
    lx = [-33 + r.uniform(-9, 5) for _ in ys]
    right = [(rx[i % 8] + 1, i * 32) for i in range(-2, 11)]
    left = [(lx[i % 8], i * 32 + 10) for i in range(-2, 11)][::-1]
    d = smooth_d(right, False) + "L" + smooth_d(left, False)[1:] + "Z"
    return rough(path(d, lin("#e6e7ee", "#fbfbff", a=0), "#aeb0bc", .8), freq=.05, amount=.27, seed=6, tile=(-42, 0, 48, 256))


asset("ramps/cliff-snow.png", 48, 256, cliff_snow(), "snow on the face the player drops along, tiles between slab and curve", anchor=(42, 0))
