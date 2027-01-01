"""Sky, clouds, ground, sea and the obstacles."""
import json
import math
from pathlib import Path

from artkit import *

TRACED = json.loads((Path(__file__).parent / "traced.json").read_text())


def mix(a, b, t):
    ca, cb = (tuple(int(c[i:i + 2], 16) for i in (1, 3, 5)) for c in (a, b))
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(ca, cb))


def keyed(keys, t):
    for (t0, *c0), (t1, *c1) in zip(keys, keys[1:]):
        if t <= t1:
            return [mix(a, b, (t - t0) / (t1 - t0)) for a, b in zip(c0, c1)]
    return list(keys[-1][1:])


# --- sky ---------------------------------------------------------------------------------------
# altitude share, top of the screen, middle, bottom
SKY = [(0, "#8ec8f0", "#c3e3f7", "#f2fafe"), (.12, "#74b7ea", "#a9d6f4", "#dcf0fb"), (.3, "#4594d8", "#7dbceb", "#b4dcf5"),
       (.5, "#2461ad", "#4387ce", "#7ab6e4"), (.68, "#123a7c", "#235ba6", "#437fc4"), (.84, "#081c49", "#10336c", "#1f5396"),
       (1, "#02040c", "#050d25", "#0b1f49")]


def sky_columns():
    out = ""
    for f in range(400):
        a, b, c = keyed(SKY, f / 399)
        out += rect(f, 0, 1.6 if f < 399 else 1, 480, lin(a, b, c), None)
    return out


asset("sky/altitude.png", 400, 480, sky_columns(), scale=1,
      use="sky colour table: column N is the full-height sky for `sky` frame N+1 (altitude / 1000 ft x 400); stretch one column over the stage")


def stars():
    r = rng(11)
    out = ""
    for i in range(170):
        x, y, s = r.uniform(0, 640), r.uniform(0, 480), r.choice((.5, .6, .7, .9, 1.2))
        out += circ(x, y, s, r.choice(("#fff", "#fff", "#cfe4ff", "#ffeccb")), None, opacity=round(r.uniform(.35, 1), 2))
    for i in range(9):
        x, y, s = r.uniform(20, 620), r.uniform(20, 460), r.uniform(2.5, 4.5)
        out += circ(x, y, s * 1.6, rad((0, "#fff", .55), (1, "#fff", 0)), None) + poly(star(x, y, s, s * .16, 4), "#fff", None)
    return out


asset("sky/stars.png", 640, 480, stars(), "screen overlay above roughly 500 ft; fade in to full at 1000 ft")


def shade():
    r = rng(5)
    out = ""
    for _ in range(15):
        x, y = r.uniform(0, 640), r.uniform(60, 460)
        w, h = r.uniform(90, 210), r.uniform(10, 34)
        for dx in (-640, 0, 640):
            out += oval(x + dx, y, w, h, "#fff", None, opacity=round(r.uniform(.12, .3), 2))
    return blur(16, out, sy=9)


asset("sky/shade.png", 640, 480, clip("M0 0H640V480H0Z", shade()), scale=1,
      use="`sky.shade`: faint haze that scrolls at 0.2 x camera speed and repeats every 640 px")

# --- clouds ------------------------------------------------------------------------------------
CLOUDS = [
    [(-92, 18, 30), (-60, 0, 40), (-18, -16, 48), (32, -8, 42), (70, 8, 34), (100, 22, 22)],
    [(-70, 14, 28), (-38, -4, 36), (6, 4, 40), (42, -14, 38), (82, 12, 30)],
    [(-104, 22, 20), (-76, 10, 30), (-34, 6, 34), (6, -14, 44), (46, 2, 36), (78, -2, 30), (108, 18, 22)],
    [(-52, 12, 26), (-22, -8, 34), (18, -2, 38), (52, 14, 26)],
]


def cloud(k):
    lobes = CLOUDS[k]
    base = 38
    mask = "".join(f"M{n(x - r)} {n(y)}A{r} {r} 0 1 1 {n(x + r)} {n(y)}A{r} {r} 0 1 1 {n(x - r)} {n(y)}Z" for x, y, r in lobes)
    x0, x1 = lobes[0][0] - lobes[0][2], lobes[-1][0] + lobes[-1][2]
    mask += f"M{x0 + 12} {base - 26}H{x1 - 10}V{base}H{x0 + 12}Z"
    white = "".join(circ(x, y, r, rad((0, "#ffffff"), (.62, "#fbfdff"), (1, "#dfe9f1"), at=(.42, .3), r=.72), None) for x, y, r in lobes)
    puff = clip(mask, rect(-160, -80, 320, 160, "#e6eef5", None), white,
                rect(-160, base - 34, 320, 34, lin(("0", "#b9cbdb", 0), ("1", "#a9bfd2", .75)), None))
    # a flat, soft belly
    return clip(f"M-170 -90H170V{base - 7}Q{x1 - 6} {base} {x1 - 26} {base}H{x0 + 26}Q{x0 + 6} {base} -170 {base - 7}Z", puff)


CLOUD_SIZES = [(300, 110), (240, 90), (340, 120), (200, 80)]  # `scenery.rs`

for k, (w, h) in enumerate(CLOUD_SIZES):
    left, right = min(x - r for x, _, r in CLOUDS[k]), max(x + r for x, _, r in CLOUDS[k])
    top = min(y - r for _, y, r in CLOUDS[k])
    sx, sy = w / (right - left), h / (38 - top)
    art = at(-(left + right) / 2 * sx, -(top + 38) / 2 * sy, cloud(k), sx=sx, sy=sy)
    # The game shows them at up to 2.5 times their size, so blur upwards as well: a sideways blur alone
    # leaves a hard step above every lobe.
    frames = [art] + [blur(s, art, sy=sy) for s, sy in ((9, 2.5), (18, 5), (32, 8))]
    asset(f"clouds/cloud-{k + 1}.png", w + 200, h + 60, frames, cols=1, anchor=(w / 2 + 100, h / 2 + 30), scale=2.5,
          use="cloud, frame 0 sharp to 3 streaked: pick by the blur value (0-400) of blurClouds, L6920")

# --- ground ------------------------------------------------------------------------------------
G_TOP, G_DEEP = 40, 260
SNOW_LINE = 12  # `GROUND_SURFACE_OFFSET` in placement.rs: the snow is this far below `ground1._y`
DEEP = "#a9c3d2"


def snow_strip(profile, tint, seed, w=500, texture=.2):
    d = smooth_d([(0, 0)] + profile + [(w, 0)], False) + f"L{w} {G_DEEP}L0 {G_DEEP}Z"
    d = d.replace("M0 0", "M0 0")
    body = path(d, lin((0, tint[0]), (.16, tint[1]), (.5, tint[2]), (1, tint[3]), box=(0, -G_TOP, 0, G_DEEP)), None)
    return d, rough(body, freq=.04, amount=texture, seed=seed, tile=(0, -G_TOP, w, G_TOP + G_DEEP))


def drift(x, y, w, h, op=.5):
    return path(f"M{x - w} {y}Q{x - w * .2} {y - h} {x + w * .3} {y - h * .5}T{x + w} {y}Q{x} {y + h * .6} {x - w} {y}Z",
                lin(("0", "#fff", op), ("1", "#9db5c6", op * .8)), None)


def rock(x, y, s, seed):
    p = [(a, b * .72) for a, b in ring(0, 0, 13, 13, 8, .22, seed, 10)]
    d = poly_d(p)
    return at(x, y, path(d, rad("#8d8b88", "#4f4d4c", at=(.35, .25), r=.9), INK, 1.4),
              clip(d, poly([(-14, -12), (12, -12), (6, -4), (-3, -5.5), (-14, -1)], "#f7f9fc", None)),
              path("M-15 7Q0 2 15 7L15 13L-15 13Z", "#f1f5f9", None), s=s)


def shard(x, y, s):
    return at(x, y, poly([(-9, 6), (-4, -15), (1, -9), (5, -23), (11, 6)], lin("#f4fbfe", "#9fc7d8"), "#7ea7b8", 1),
              line([(-4, -15), (-1, 5)], "#fff", 1.2, opacity=.8), line([(5, -23), (4, 5)], "#8fb6c6", 1), s=s)


def prints(x, y, k):
    return "".join(oval(x + i * 15, y + (i % 2) * 5, 4.6, 1.9, "#9db6c7", None, opacity=.75) for i in range(k))


def sign(x, y, s, label):
    return at(x, y, rect(-2.5, -28, 5, 32, "#7b5a3a", INK, 1.4),
              poly([(-19, -35), (17, -37), (24, -29), (18, -20), (-19, -19)], lin("#b98f5e", "#8d6840"), INK, 1.5),
              text(-1, -23.5, label, 11, "note", "#2c1d10", "middle"), path("M-9 5Q0 -1 9 5Z", "#fff", None), s=s, r=-4)


FEATURES = [
    [], [rock(130, 5, .8, 2)], [shard(352, 0, .8), shard(371, 2, .55)], [prints(190, 14, 11)], [rock(402, 6, 1.05, 5), rock(378, 8, .5, 6)],
    [], [shard(92, 1, .7), rock(300, 8, .6, 9)], [prints(60, 18, 8), prints(300, 10, 6)], [sign(240, 2, .8, "FLY!")],
    [at(300, 2, curve([(-12, 2), (-3, -13), (4, -22)], "#4c3a2a", 2.4), curve([(-3, -13), (-13, -20)], "#4c3a2a", 1.6),
        curve([(0, -17), (11, -21)], "#4c3a2a", 1.4))],
]


def ground(i):
    r = rng(100 + i)
    prof = [(x, r.uniform(-4.2, 2.4)) for x in range(46, 470, 42)]
    d, body = snow_strip(prof, ("#ffffff", "#fdfeff", "#dfe9f1", DEEP), 7)
    extra = "".join(drift(r.uniform(40, 460), r.uniform(26, 190), r.uniform(26, 78), r.uniform(4, 11), .45) for _ in range(9))
    d2 = smooth_d([(0, 0)] + prof + [(500, 0)], False)
    return body + clip(d, extra) + path(d2, None, "#9fb4c4", 1.1, opacity=.55) + "".join(FEATURES[i])


for i in range(10):
    asset(f"ground/ground-{i + 1:02d}.png", 500, G_TOP + G_DEEP, ground(i), anchor=(0, G_TOP - SNOW_LINE),
          use="ground_over tile, the snow line is 12 px below y = 0; pick at random for the original's 47 frames", fill_below=DEEP)

BACK = ("#f3f8fc", "#e6eff6", "#cadae6", "#a4bccd")


def back(i):
    r = rng(300 + i)
    hills = ""
    for layer, (h, tone) in enumerate(((64, "#d3e1ec"), (40, "#e0eaf2"))):
        for _ in range(2 if i != 4 else 3):
            cx, w, hh = r.uniform(120, 380), r.uniform(70, 118), h * r.uniform(.55, 1)
            peak = [(cx - w, 6), (cx - w * .55, -hh * .42), (cx - w * .2, -hh * .86), (cx, -hh), (cx + w * .25, -hh * .72),
                    (cx + w * .6, -hh * .34), (cx + w, 6)]
            dd = poly_d(wobble(peak, 3, i * 7 + layer))
            hills += path(dd, lin("#fafdff", tone), None) + clip(dd, poly([(cx, -hh - 4), (cx + w * .1, -hh * .5), (cx - w * .06, -hh * .2),
                                                                             (cx + w * .16, 8), (cx + w, 8), (cx + w, -hh)], "#a9c0d1", None, opacity=.5))
    prof = [(x, r.uniform(-7, 2)) for x in range(60, 460, 55)]
    _, body = snow_strip(prof, BACK, 9, texture=.14)
    igloo = ""
    if i == 2:
        dome = "M-26 3A26 24 0 0 1 26 3Z"
        igloo = at(330, 0, path(dome, lin("#ffffff", "#c4d6e3"), "#8ba6b8", 1.2),
                   clip(dome, curve([(-26, -9), (26, -9)], "#a5bccb", 1), curve([(-20, -16), (20, -16)], "#a5bccb", 1),
                        *[line([(x, -9), (x * 1.05, 3)], "#a5bccb", 1) for x in (-13, 1, 14)]),
                   path("M4 3V-5A7 7 0 0 1 18 -5V3Z", "#4d6675", "#8ba6b8", 1.6))
    return hills + igloo + body


for i in range(6):
    asset(f"ground/back-{i + 1}.png", 500, 90 + G_DEEP, back(i), anchor=(0, 90 - SNOW_LINE), scale=1.5,
          use="distant ground tile behind the player (moves at 0.25 x camera speed)", fill_below=BACK[3])


COAST_W = 284  # the snow ends at x = 250, `GROUND_END_WIDTH`


def cliff(top, tones, seed, w=COAST_W):
    """Coast: the snow breaks off into an ice cliff that carries on under the sea."""
    r = rng(seed)
    edge = [(w - 34, 3), (w - 18, 16), (w - 26, 34), (w - 15, 62), (w - 28, 100), (w - 20, 150), (w - 40, 205), (w - 34, G_DEEP + 1)]
    d = smooth_d([(0, 0), (60, -2), (130, 1), (200, -1)] + edge, False) + f"L0 {G_DEEP + 1}Z"
    body = rough(path(d, lin((0, tones[0]), (.16, tones[1]), (.5, tones[2]), (1, tones[3]), box=(0, -top, 0, G_DEEP)), None),
                 freq=.04, amount=.2, seed=7)
    face = poly([(w - 58, 24), (w - 24, 14), (w - 28, 100), (w - 60, G_DEEP + 8), (w - 90, G_DEEP + 8), (w - 66, 110)], "#fff", None, opacity=.28)
    for y in (52, 104, 168, 226):
        x, k = w - r.uniform(34, 62), r.uniform(9, 17)
        face += poly([(x, y), (x + k, y - k * .5), (x + k * .8, y + k * 1.7), (x - k * .3, y + k * 1.5)], "#fff", None, opacity=.3)
        face += line([(x + k, y - k * .5), (x + k * .8, y + k * 1.7), (x - k * .3, y + k * 1.5)], "#8db1c4", 1, opacity=.6)
    lip = "".join(path(f"M{x - 5} {y - 2}L{x + 5} {y - 3}L{x + 1} {y + l}Z", "#f6fbfe", "#a8c2d0", .6)
                  for x, y, l in ((w - 40, 6, 18), (w - 30, 10, 27), (w - 22, 17, 16)))
    return body + clip(d, face) + lip


asset("ground/coast.png", COAST_W, G_TOP + G_DEEP, cliff(G_TOP, ("#ffffff", "#fdfeff", "#dfe9f1", DEEP), 3), anchor=(0, G_TOP - SNOW_LINE),
      use="ground_end: right edge of the land, ends at x = 250; sea level is 60 px below y = 0; continue downwards with coast-tile", fill_below=DEEP)
asset("ground/back-coast.png", COAST_W, G_TOP + G_DEEP, cliff(G_TOP, BACK, 8), anchor=(0, G_TOP - SNOW_LINE), scale=1.5,
      use="ground_behind_end: right edge of the distant ground", fill_below=BACK[3])


def coast_tile():
    r = rng(21)
    xs = [250, 244, 253, 242, 248, 255, 246, 252]
    edge = [(xs[i % 8], i * 32) for i in range(-2, 11)]
    d = "M0 -64L" + smooth_d(edge, False)[1:] + "L0 320Z"
    marks = "".join(poly([(x, y), (x + k, y - k * .5), (x + k * .8, y + k * 1.7), (x - k * .3, y + k * 1.5)], "#fff", None, opacity=.22)
                    + line([(x + k, y - k * .5), (x + k * .8, y + k * 1.7), (x - k * .3, y + k * 1.5)], "#8db1c4", 1, opacity=.5)
                    for x, y, k in ((206, 30, 15), (180, 88, 11), (212, 150, 12), (190, 205, 14)))
    return path(d, lin((0, DEEP), (.7, DEEP), (1, "#c6dbe6"), a=0), None) + clip(d, marks)


asset("ground/coast-tile.png", COAST_W, 256, coast_tile(), "underwater ice wall below coast.png, tiles vertically")

# --- sea ---------------------------------------------------------------------------------------


def waves(phase, w=800):
    def y(x, k):
        t = 2 * math.pi * x / w
        return 3.2 * math.sin(5 * t + phase * math.pi / 2 + k) + 1.7 * math.sin(11 * t - phase * math.pi / 2 + k * 2)

    top = [(x, y(x, 0)) for x in range(-40, w + 41, 10)]
    mid = [(x, y(x, 1.3) + 11) for x in range(-40, w + 41, 10)]
    low = [(x, y(x, 2.4) + 25) for x in range(-40, w + 41, 10)]
    close = f"L{w + 40} 70L-40 70Z"
    out = path(smooth_d(top, False) + close, lin((0, "#8ccbe8"), (.35, "#4d9fce"), (1, "#2f7fb4"), box=(0, -6, 0, 60)), None)
    out += path(smooth_d(mid, False) + close, "#2f7fb4", None, opacity=.42)
    out += path(smooth_d(low, False) + close, "#2f7fb4", None, opacity=.62)
    out += rect(-40, 40, w + 80, 30, lin(("0", "#2f7fb4", 0), ("1", "#2f7fb4", 1)), None)
    out += path(smooth_d(top, False), None, "#f2fbff", 2.6, opacity=.92)
    out += path(smooth_d([(x, yy + 3.4) for x, yy in top], False), None, "#ffffff", 1, opacity=.4)
    return out


asset("sea/surface.png", 800, 72, [waves(p) for p in range(4)], cols=1, anchor=(0, 12), scale=1.5,
      use="sea_mc tile, y = 0 is sea level; loop the 4 frames slowly (about 6 ticks each) and put depth.png under it")
asset("sea/surface-front.png", 800, 72, [g(waves(p), opacity=.55) for p in range(4)], cols=1, anchor=(0, 12), scale=1.5,
      use="same waves, see-through, for a layer in front of the player and the floating obstacles")
asset("sea/depth.png", 16, 1024, rect(0, 0, 16, 1024, lin((0, "#2f7fb4"), (.12, "#246a9d"), (.4, "#134569"), (.75, "#09273f"), (1, "#04131f")), None),
      scale=1, use="water colour by depth: stretch to the stage width and 3000 px tall, starting 60 px below sea level")


def rays():
    out = ""
    for x, w, op in ((60, 46, .3), (190, 80, .22), (330, 38, .32), (430, 96, .2), (570, 54, .28)):
        out += poly([(x, -10), (x + w * .5, -10), (x + w * 1.5 - 130, 480), (x - w - 130, 480)],
                    lin(("0", "#e6f8ff", op), ("1", "#e6f8ff", 0)), None)
    r = rng(4)
    motes = "".join(circ(r.uniform(0, 640), r.uniform(0, 480), r.uniform(.8, 2), "#dff4ff", None, opacity=round(r.uniform(.15, .45), 2)) for _ in range(46))
    return blur(7, out) + motes


asset("sea/rays.png", 640, 480, rays(), scale=1, use="screen overlay while under water; fade out with depth")
asset("sea/tint.png", 8, 8, rect(0, 0, 8, 8, "#1c5f92", None, opacity=.32), "flat water tint to stretch over things under water, if wanted", scale=1)

# --- obstacles ---------------------------------------------------------------------------------


def crack(x, y, ang, length, r, w=3.0, depth=0):
    """A branching crack; dark line with a lit lower edge, like the pack's broken ice."""
    p, a, out, run = [(x, y)], ang, "", 0
    while run < length:
        a += r.uniform(-.75, .75)
        a = ang + max(-.9, min(.9, a - ang))
        s = length * r.uniform(.07, .16)
        run += s
        p.append((p[-1][0] + s * math.cos(a), p[-1][1] + s * math.sin(a)))
        if depth < 2 and r.random() < .42:
            out += crack(*p[-1], a + r.choice((-1, 1)) * r.uniform(.5, 1.1), length * r.uniform(.25, .45), r, w * .6, depth + 1)
    k = len(p)
    up, dn = [], []
    for i, (px, py) in enumerate(p):
        t = w * (1 - i / (k - 1)) / 2 + w * .08
        up.append((px + t * math.sin(ang), py - t * math.cos(ang)))
        dn.append((px - t * math.sin(ang), py + t * math.cos(ang)))
    return line([(a + w * .45, b + w * .5) for a, b in p], "#ffffff", w * .5, opacity=.75) + poly(up + dn[::-1], "#4e6674", None) + out


def damage(outline, level, hits, unit, seed):
    r = rng(seed)
    d = poly_d(outline)
    out = ""
    for x, y, a in hits[:level]:
        for j in range(3 + level):
            out += crack(x, y, a + (j - 1 - level / 2) * .62 + r.uniform(-.15, .15), unit * r.uniform(.55, 1), r, unit * .034)
        out += poly([(x + px, y + py) for px, py in ring(0, 0, unit * .1, unit * .1, 9, .4, seed + x)], "#5b7583", None, opacity=.85)
    return clip(d, out)


def jagged(x0, x1, y, amp, step, seed, crater=0):
    """Break line: a bowl knocked out on the side the player came from, with a spire left behind."""
    r = rng(seed)
    out, x = [], x0

    def base(x):
        t = (x - x0) / (x1 - x0)
        return y - crater * (max(0, 1 - ((t - .72) / .13) ** 2) + .45 * max(0, 1 - ((t - .24) / .08) ** 2) + .25 * t)

    while x < x1:
        out.append((x, base(x) + r.uniform(-amp, amp)))
        x += r.uniform(step * .5, step * 1.4)
    return out + [(x1, base(x1) + r.uniform(-amp, amp))]


def chunk(x, y, s, seed, hi="#ffffff", lo="#c3d3dc"):
    p = ring(0, 0, 1, .78, 7, .28, seed, seed * 37 % 90)
    d = poly_d([(a * s, b * s) for a, b in p])
    return at(x, y, path(d, lin(hi, lo, a=70), "#8aa3b1", max(1, s * .02)),
              clip(d, poly([(-s, -s), (s * .35, -s), (-s * .1, s * .05), (-s, s * .25)], "#fff", None, opacity=.6)), r=seed * 53 % 40 - 20)


def stump(outline, cut, fill, sw):
    """What is left of an ice obstacle below a jagged break line."""
    xs = [p[0] for p in outline]
    bottom = max(p[1] for p in outline) + 10
    keep = poly_d(cut + [(max(xs) + 50, bottom), (min(xs) - 50, bottom)])
    d = poly_d(outline)
    back = [(x + 6 * sw, y - 9 * sw) for x, y in cut]
    inner = clip(d, path(poly_d(back + [(max(xs) + 50, bottom), (min(xs) - 50, bottom)]), "#8fb0c0", None))
    return inner + clip(keep, path(d, fill, None), clip(d, line(cut, "#ffffff", 5 * sw)))


WALL, BERG, HILL = TRACED["the-wall"], TRACED["iceberg"], TRACED["snow-hill"]
WALL_FILL = lin((0, "#ffffff"), (.36, "#e4e6e7"), (.63, "#96adb6"), (1, "#96adb6"), box=(0, -1911, 0, 1188))
BERG_FILL = lin((0, "#e8e9e9"), (.3, "#dbe1e4"), (1, "#b2c8d3"), box=(0, -500, 0, 500))
# `bounds` of each obstacle in placement.rs: x, y, width, height around its position
BOUNDS = {"the-wall": (-1376, -3000, 2752, 4840), "iceberg": (-400, -800, 800, 979), "snow-hill": (-303, -456, 606, 468),
          "snowpile": (-135, -138, 271, 150)}


def big(file, shape, body, use, scale, top=0., cols=None):
    """Fits art drawn around a traced outline into the obstacle's bounds; `top` crops empty sky."""
    x, y, w, h = BOUNDS[shape]
    xs, ys = [p[0] for p in TRACED[shape]], [p[1] for p in TRACED[shape]]
    sx, sy = w / (max(xs) - min(xs)), h / (max(ys) - min(ys))
    dx, dy = x - min(xs) * sx, y - min(ys) * sy
    place = lambda art: at(dx, dy, art, sx=sx, sy=sy)
    y += h * top
    asset(f"obstacles/{file}.png", w + 16, h * (1 - top) + 12, [place(b) for b in body] if cols else place(body), use,
          anchor=(8 - x, 8 - y), scale=scale, cols=cols)


WALL_SCALE = .84  # keeps the texture within 4096 px
big("the-wall", "the-wall", path(poly_d(WALL), WALL_FILL, None), "The Wall, idle; the pack's shape redrawn sharp enough for its size on stage", WALL_SCALE)
big("iceberg", "iceberg", path(poly_d(BERG), BERG_FILL, None), "Iceberg, idle; the pack's shape redrawn sharp enough for its size on stage", 2)

wall_low = jagged(-1000, 1000, -300, 70, 105, 2, crater=620)
rubble = lambda xs, y, s, seed: "".join(chunk(x, y - s * f * .45, s * f, seed + i) for i, (x, f) in enumerate(xs))
big("the-wall-kill", "the-wall", stump(WALL, wall_low, WALL_FILL, 3)
    + rubble([(-360, .8), (-210, 1.1), (-70, .7), (90, 1.2), (180, .6), (470, .5)], -290, 95, 3), "The Wall, destroyed", WALL_SCALE, top=.26)
wall_low2 = jagged(-1000, 1000, 110, 45, 90, 5, crater=70)
big("the-wall-overkill", "the-wall", stump(WALL, wall_low2, WALL_FILL, 3)
    + rubble([(-640, .5), (-410, .9), (-60, .6), (240, .8), (520, .55)], 120, 90, 21), "The Wall, overkilled: next to nothing left above the sea", WALL_SCALE, top=.58)
big("iceberg-kill", "iceberg", stump(BERG, jagged(-440, 440, 60, 22, 40, 8, crater=190), BERG_FILL, 1.2)
    + rubble([(-150, .8), (-60, 1.2), (40, .8), (95, .6), (300, .5)], 54, 36, 11), "Iceberg, destroyed", 2, top=.24)
big("iceberg-overkill", "iceberg", stump(BERG, jagged(-440, 440, 372, 20, 40, 15), BERG_FILL, 1.2)
    + rubble([(-260, .6), (-160, .9), (-20, .6), (110, 1), (230, .7)], 384, 34, 31), "Iceberg, overkilled: broken off at the water line", 2, top=.78)

ROCK_FILL = lin("#9b8b7c", "#5f5146", a=20)


def hill_overkill():
    r = rng(6)
    out = ""
    for x, w, h in ((-128, 46, 15), (-30, 30, 9), (52, 58, 19), (150, 30, 10)):
        p = [(x - w, 0)] + [(x - w + 2 * w * t, -h * math.sin(math.pi * t) * r.uniform(.6, 1.15)) for t in (.15, .3, .45, .6, .75, .88)] + [(x + w, 0)]
        out += poly(p, ROCK_FILL, None) + path(f"M{x - w * .5} {n(-h * .7)}Q{x} {n(-h * 1.25)} {x + w * .4} {n(-h * .6)}Q{x} {n(-h * .55)} {x - w * .5} {n(-h * .7)}Z", "#f4f6f8", None)
    return out


asset("obstacles/snow-hill-overkill.png", 620, 60, at(0, SNOW_LINE, hill_overkill(), s=1.5),
      "Snow Hill, overkilled (the pack has only `overkillsmall`)", anchor=(310, 42))


def coal(x, y, s, seed):
    return poly([(x + a * s, y + b * s) for a, b in ring(0, 0, 1, .92, 7, .16, seed)], rad("#6a6a6c", "#1d1d1f", at=(.4, .35)), INK, .3)


def snowman_overkill():
    r = rng(2)
    p = [(-17, 0), (-14, -3.4), (-9, -2.6), (-5, -5.6), (1, -3.2), (6, -4.8), (11, -2.4), (17, -.4), (17, 0)]
    out = rough(blob(p, lin("#ffffff", "#cfd0da"), INK, .9, tension=.4), freq=.2, amount=.2)
    return out + coal(-6, -1.6, 1.5, 3) + coal(4, -1.3, 1.3, 5) + coal(20, -.9, 1.2, 8) + coal(-21, -.8, 1, 9)


asset("obstacles/snowman-overkill.png", 50, 14, at(0, SNOW_LINE, snowman_overkill()), "Snowman, overkilled (frame 4)", anchor=(25, 0), scale=4)

CRACKS = {  # where the hits land (x, y, direction), crack length, render scale
    "the-wall": ([(-330, -640, 0.1), (-190, -1180, .3), (-520, -160, -.2)], 620, .25),
    "iceberg": ([(-262, -210, .1), (-190, -330, .5), (-330, -60, -.2)], 210, 1),
    "snow-hill": ([(-104, -128, .2), (-62, -196, .5), (-150, -44, -.1)], 86, 1.5),
    "snowpile": ([(-52, -56, .2), (-24, -88, .6), (-78, -22, -.1)], 42, 2),
}
for name, (hits, unit, scale) in CRACKS.items():
    big(f"damage/{name}", name, [damage(TRACED[name], lv, hits, unit, 40 + lv) for lv in (1, 2, 3)],
        "see-through cracks to lay over the idle image at about 25, 50 and 75% damage; the original shows none, so this is optional", scale, cols=3)
