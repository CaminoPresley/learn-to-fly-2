"""Flight sprites, all drawn in player space so they stack without offsets.

(0, 0) is the player clip's own origin: the middle of the body, with the belly 5 px below it
(`BELLY` in crates/core/src/flight/placement.rs). The sleigh reaches down to `SLEIGH_BOTTOM`, the
boost is strapped along the back and the glider goes above. Everything points right at rotation 0.

The drawings below were laid out with the belly at y = -7; `part` moves them to that origin.
"""
import math

import cast
from artkit import *

LINE = 1.15
DY = 12


def part(path, w, h, body, use, anchor, scale, dy=DY, **extra):
    frames = [at(0, dy, b) for b in body] if isinstance(body, list) else at(0, dy, body)
    asset(path, w, h, frames, use, anchor=(anchor[0], anchor[1] - DY), scale=scale, **extra)


STEEL = lin("#f2f3f5", "#8d9096", "#d3d5d9", "#6d7077")
STEEL_D = lin("#8e9095", "#4b4d52", "#75787e", "#34363a")
WOOD = lin("#a3896a", "#6b5140")
OMEGA_BLACK = lin("#4d4d50", "#17171a", "#0a0a0b")
STRAP = "#2f2a26"


def lying(figure, s=.4):
    """Turns a standing figure onto its belly, head to the right."""
    return at(-20, -20.6, figure, r=84, s=s)


# --- bodies ------------------------------------------------------------------------------------


def dynamite():
    """Drawn in the dummy's traced space, over the head."""
    red = lin("#ff6a5c", "#d3160f", "#7d0a06", a=90)
    p = "".join(rect(330, 110 + i * 62, 440, 62, red, INK, 14, 16) for i in (0, 1))
    p += poly([(480, 90), (560, 90), (640, 250), (560, 250)], lin("#e9e9ea", "#9b9b9e"), INK, 12)
    p += poly([(600, 90), (680, 90), (560, 250), (480, 250)], lin("#f6f6f7", "#aaaaad"), INK, 12)
    return at(-10, -30, p + curve([(335, 142), (270, 120), (262, 175), (300, 190)], INK, 18), r=-8)


def c4():
    p = path("M205 560C360 660 620 700 800 640L800 705C600 765 340 730 200 630Z", "#7b3a22", INK, 12)
    for x, y, r in ((270, 560, 14), (440, 610, 6), (620, 610, -6)):
        p += at(x, y, rect(0, 0, 120, 128, lin("#efe9d8", "#aaa392"), INK, 12, 8), rect(18, 20, 84, 88, None, "#8c8674", 5),
                text(60, 80, "C4", 44, "black", "#57513f", "middle"), r=r)
    return p


def warhead():
    band = "M338 60L700 60L728 245C620 215 440 215 322 262Z"
    p = path(band, lin("#bdbfc1", "#77797c", a=0), INK, 16)
    p += clip(band, rect(300, 60, 460, 44, lin("#d8d9da", "#a9abad"), None), rect(300, 98, 460, 8, INK, None))
    p += text(520, 96, "DANGER", 44, "black", "#c4231c", "middle")
    p += circ(520, 172, 50, "#f1cc18", INK, 8)
    for a in (90, 210, 330):
        t0, t1 = math.radians(a - 30), math.radians(a + 30)
        p += path(f"M520 172L{n(520 + 42 * math.cos(t0))} {n(172 + 42 * math.sin(t0))}A42 42 0 0 1 {n(520 + 42 * math.cos(t1))} {n(172 + 42 * math.sin(t1))}Z", "#1b1b1b", None)
    return p + circ(520, 172, 11, "#f1cc18", INK, 5) + circ(400, 175, 16, "#3b3c3e", INK, 6) + circ(640, 170, 16, "#3b3c3e", INK, 6)


BODIES = {
    "snow": ("0", cast.dummy()), "sand": ("1", cast.dummy()), "iron-pellets": ("2", cast.dummy()),
    "cast-iron": ("3", cast.dummy("iron")), "osmium": ("4", cast.dummy("osmium")), "dyna-might": ("5", cast.dummy(extra=dynamite())),
    "c4": ("6", cast.dummy(extra=c4())), "nuclear-warhead": ("7", cast.dummy(extra=warhead())), "dark-matter": ("8", cast.dummy("dark")),
}


def body_asset(name, art, use):
    part(f"player/body/{name}.png", 64, 56, art, use, anchor=(32, 50), scale=4)


def sand_leak(color):
    r = rng(4)
    return "".join(circ(-21 - r.uniform(0, 8), -13 + r.uniform(-4, 5), r.uniform(.35, .8), color, None) for _ in range(13))


for name, (idx, art) in BODIES.items():
    tail = sand_leak("#a48d6a") if name == "sand" else sand_leak("#46474b") if name == "iron-pellets" else ""
    body_asset(name, tail + lying(art), f"player.payload frame {int(idx) + 1}: the dummy filled with payload {idx}")
body_asset("penguin", lying(cast.penguin_side(True, beak="ahead")), "player.payload frame `penguin`: Classic and Arcade")

# --- sleighs -----------------------------------------------------------------------------------


def runner(x0, x1, y, col=STEEL):
    return path(f"M{x0} {y}H{x1 - 5}Q{x1 + 1} {y} {x1 + 3} {y - 5.5}", None, INK, 3.3) + path(f"M{x0} {y}H{x1 - 5}Q{x1 + 1} {y} {x1 + 3} {y - 5.5}", None, "#c9ccd1", 1.5)


def plank(nails):
    d = "M-27 -7L25 -7.6L28 -4.4L27 -1.6L-27 -1.6Z"
    p = path(d, WOOD, INK, LINE) + clip(d, line([(-27, -4.6), (28, -4.8)], "#53402f", .6), line([(-14, -7), (2, -5.4), (20, -7)], "#c2a784", .7, opacity=.7))
    if nails:
        for x, a in ((22, -14), (17, 8), (-23, -6)):
            p += at(x, -7, line([(0, 1), (0, -4)], "#1b1b1b", 1.3), line([(-1.7, -4), (1.7, -4)], "#1b1b1b", 1.4), r=a)
    else:
        p += clip(d, path("M-27 -8H28L18 -4H-27Z", "#fff", None, opacity=.2))
    return p


def toboggan():
    wood = lin("#d0c1a5", "#8d7c62")
    run = "M-29 -1.4H18C27 -1.4 33 -6 32.4 -12C31.6 -16.6 26 -17.4 24.4 -14.2C23.4 -11.6 26 -10.2 27.8 -11.8C28 -7.4 24 -4.4 17 -4.4H-29Z"
    p = "".join(rect(x, -9, 4, 6, "#6f6049", INK, .9) for x in (-24, -4, 14)) + path(run, wood, INK, LINE)
    p += rect(-29, -11.6, 49, 3.6, wood, INK, LINE, .8) + "".join(line([(x, -11.4), (x, -8.4)], "#6f6049", .7) for x in (-19, -9, 1, 11))
    return p


def bobsled(main, trim, dark, badge=False):
    d = "M-33 -8C-34 -13 -31 -17.5 -26 -17.5L-20 -15.5C-8 -14.6 6 -13.6 16 -12.4C26 -11 35 -8.6 36 -5.6C35 -3 28 -2.4 18 -2.4H-26C-31 -2.4 -33 -4.6 -33 -8Z"
    p = runner(-28, -12, .8) + runner(8, 27, .8)
    p += "".join(line([(x, -3), (x, .6)], INK, 1.6) for x in (-23, -16, 13, 22))
    p += path(d, main, INK, LINE) + clip(d, path("M18 -20L40 -8L38 0L26 -1Q30 -7 18 -14Z", trim, INK, .7),
                                         path("M-33 -13Q0 -11 34 -7L30 -9Q0 -14 -30 -16Z", "#fff", None, opacity=.45 if not badge else .16))
    p += path("M-28 -13.6C-18 -11.6 0 -10.8 14 -10.4L10 -13C0 -14 -14 -14.8 -26 -16.4Z", dark, INK, .7)
    if badge:
        p += omega(3, -4.2, 7.5)
    return p


def box_base(col=WOOD, trim=None):
    d = "M-26 -8.4H24L27 -5.4V-1.4H-26Z"
    return path(d, col, INK, LINE) + line([(-26, -5), (27, -5.2)], trim or "#46362a", .6)


def spring(h, col="#aeb1b6", rings=4, w=13, flat=False):
    """A coil from the board at y = -8 up by `h`; compressed when h is small."""
    p = ""
    for i in range(rings):
        y = -9 - h * i / (rings - 1)
        ww = w - (i * 1.7)
        p += oval(0, y, ww, 2.3, None, INK, 2.9) + oval(0, y, ww, 2.3, None, col, 1.4)
    return p


def spring_box(t):
    h = [6.5, 5, 16, 23, 19, 21][t]
    return box_base() + spring(h)


def bouncy(t):
    """Trampoline frame. The mat snaps up as the player is thrown."""
    bow = [2.2, 4, -7, -3, 2, 0][t]
    p = box_base()
    for a, b in ((-25, -20), (25, 20)):
        p += line([(a, -8), (b, -14)], INK, 3.2) + line([(a, -8), (b, -14)], "#c4c6ca", 1.6)
    d = f"M-24 -14Q0 {n(-14 + bow * 2.0)} 24 -14L23 -16.4Q0 {n(-16.4 + bow * 2.0)} -23 -16.4Z"
    return p + path(d, lin("#ff8d84", "#d5312b"), INK, LINE) + "".join(circ(x, -15 + bow * (1 - (x / 24) ** 2), .9, "#c4c6ca", INK, .5) for x in (-22, -11, 0, 11, 22))


def boom_box(t):
    p = box_base()
    lid = [0, 0, -12, -26, -40, -58][t]
    crate = rect(-22, -16, 40, 8.4, lin("#d2d4d6", "#94979b"), INK, LINE)
    crate += poly([(-6, -9.2), (0, -15.4), (6, -9.2)], "#e8772a", INK, .7) + poly(star(0, -11.2, 2.2, 1, 6), "#1c1c1c", None)
    crate += text(-14, -10.2, "C4", 5, "black", "#2b2b2b", "middle") + rect(9, -13.8, 7, 1, "#6d7074", None) + rect(9, -11.8, 5, 1, "#6d7074", None)
    if t < 2:
        return p + crate + (circ(18, -16, 1.6, "#ffce3a", "#e8430a", .8) if t else "")
    blast = poly(star(0, -13, [0, 0, 24, 21, 16, 9][t], [0, 0, 14, 12, 8, 4][t], 9, jitter=.18, seed=t), rad("#fff7c8", "#ffc62e", "#ef5a10"), None, opacity=[1, 1, 1, .85, .6, .35][t])
    bits = "".join(at(x * (1 + t * .28), -14 + y * t * .55 + t * t * .3, poly(ring(0, 0, 3.2, 2, 5, .3, x), "#a8abaf", INK, .7), r=x * t * 5) for x, y in ((-14, -5), (-4, -8), (6, -7), (15, -4)))
    burnt = path("M-26 -8.4L-18 -10L-9 -8L2 -10.4L12 -8.2L24 -8.4L27 -5.4V-1.4H-26Z", lin("#4a3c30", "#2a211a"), INK, LINE)
    return burnt + blast + bits


def omega_coil(t):
    h = [6.5, 7, 20, 28, 23, 25][t]
    p = box_base(OMEGA_BLACK, "#5a5a5e") + poly([(-32, -7), (-26, -8.4), (-26, -1.4), (-32, -2.4)], "#1d1d20", INK, LINE)
    return p + omega(18, -2.4, 6) + spring(h, "#f2b51d", 5, 14)


SLEIGH_BOTTOM = [9, 9, 14, 15, 20, 20, 20, 15, 20]  # placement.rs, without "no sleigh"
DRAWN_BOTTOM = [-1.1, -1.1, -.8, 2.4, -.8, -.8, -.8, 2.4, -.8]
SLEIGHS = [
    ("the-plank", [plank(True)]), ("the-plank-mark-ii", [plank(False)]), ("good-ol-sled", [toboggan()]),
    ("bobsleigh", [bobsled(lin("#ffffff", "#c9ccd2"), "#f08a1d", "#7b8088")]),
    ("spring-box", [spring_box(t) for t in range(6)]), ("el-bouncy", [bouncy(t) for t in range(6)]),
    ("ka-boom-box", [boom_box(t) for t in range(6)]),
    ("superslide", [bobsled(OMEGA_BLACK, "#f2b51d", "#45464a", True)]), ("omega-coil", [omega_coil(t) for t in range(6)]),
]
for i, (name, frames) in enumerate(SLEIGHS):
    dy = SLEIGH_BOTTOM[i] - DRAWN_BOTTOM[i]
    note = "; frame 0 loaded, 1-5 play once when the slide meter fires" if len(frames) > 1 else ""
    part(f"player/sleigh/{name}.png", 84, 76, frames, f"sleigh {i + 1} in flight, drawn behind the body" + note, anchor=(42, 48), scale=4, dy=dy)

# --- gliders -----------------------------------------------------------------------------------


def cords(points, hub=(2, -30)):
    return "".join(line([p, hub], INK, 1.5) + line([p, hub], "#8f9196", .6) for p in points)


def kite():
    p = cords([(-22, -53), (2, -48), (24, -61)])
    d = [(-42, -48), (6, -45), (44, -64), (-3, -66)]
    tail = curve([(-42, -48), (-52, -45), (-57, -50), (-66, -46)], INK, 1.2)
    tail += "".join(at(x, y, poly([(-3, -2), (0, 0), (-3, 2)], "#e33", INK, .5), poly([(3, -2), (0, 0), (3, 2)], "#e33", INK, .5)) for x, y in ((-51, -45.4), (-60, -48.6)))
    return tail + p + poly(d, rad("#a8ffa2", "#4be345", "#22c01f"), "#1f6d1d", 1.8) + line([d[0], d[2]], "#1f7a1d", 1.3) + line([d[1], d[3]], "#1f7a1d", 1.3)


def old_glider():
    d = [(-48, -47), (44, -58), (47, -55), (6, -47.5), (-30, -43)]
    p = cords([(-26, -48), (22, -53)])
    p += poly(d, lin("#8a7750", "#5b4d33"), INK, 1.3)
    p += poly([(24, -55.6), (44, -58), (47, -55), (30, -52)], "#f3efef", INK, .8) + "".join(circ(x, y, .8, "#c62f38", None) for x, y in ((31, -54.6), (36, -55.5), (40, -56.2), (35, -53.8)))
    p += poly([(-13, -50.5), (-3, -52), (-1, -48.6), (-11, -47)], "#e8941e", "#5c3a0a", .8, stroke_dasharray="1.5 1")
    return p + line([(-49, -47), (45, -58.4)], INK, 2.8) + line([(-49, -47), (45, -58.4)], "#bfc1c4", 1.3)


def hang_glider(fill, spar, tail, badge=False):
    p = cords([(-20, -51), (14, -55), (30, -56)])
    p += poly([(-50, -53), (-38, -51), (-41, -44), (-54, -43)], tail, INK, 1.2)
    d = [(48, -58), (18, -62.5), (-30, -60), (-42, -52), (-8, -48.5), (20, -52)]
    p += poly(d, fill, INK, 1.4) + clip(poly_d(d), poly([(48, -58), (-42, -52), (-30, -60), (18, -62.5)], "#fff", None, opacity=.3 if not badge else .12))
    p += line([(47, -58), (-44, -51.4)], INK, 2.4) + line([(47, -58), (-44, -51.4)], spar, 1)
    return p + (omega(-10, -49.4, 8) if badge else "")


def high_tech():
    p = cords([(-18, -50), (14, -53)])
    p += poly([(-52, -58), (-42, -59), (-40, -50), (-50, -46)], lin("#2fb489", "#0a6a4a"), "#1d2733", 1.6) + line([(-44, -53), (-10, -52)], "#1d2733", 3)
    d = [(50, -56), (30, -61), (-4, -63), (-22, -58), (-26, -52), (-8, -49), (22, -50.5)]
    p += poly(d, lin("#2bc08f", "#0b7a55"), "#1d2733", 1.7)
    mesh = "".join(line([(x, -66), (x - 14, -46)], "#07563b", .5) + line([(x - 14, -66), (x, -46)], "#07563b", .5) for x in range(-30, 70, 5))
    return p + clip(poly_d(d), g(mesh, opacity=.5), poly([(50, -56), (-26, -54), (-4, -63), (30, -61)], "#fff", None, opacity=.16)) + line([(49, -56), (-20, -54.6)], "#1d2733", 1.4)


def wheel(x, y, r=3.4):
    return circ(x, y, r, "#2c2c2e", INK, .8) + circ(x, y, r * .42, "#c3c5c8", None)


def trike():
    p = line([(-8, -36), (-2, -58)], INK, 2.6) + line([(-8, -36), (-2, -58)], "#e2d84c", 1.2) + line([(20, -34), (0, -58)], INK, 1.4)
    p += line([(-14, -33), (-20, 1)], INK, 2.4) + line([(18, -31), (24, 1)], INK, 2.4)
    p += path("M-34 -12C-30 -6 -8 -4 12 -4.6C24 -5 34 -8 36 -12C30 -13 24 -11.6 14 -11C-4 -10 -24 -10 -34 -12Z", lin("#f3ef7c", "#c8bc2c"), INK, LINE)
    p += wheel(-20, 2) + wheel(24, 2)
    d = [(46, -62), (12, -72), (-8, -67), (-52, -55), (-50, -52), (-4, -57), (24, -57)]
    p += poly(d, lin("#ffbd98", "#dc7446"), INK, 1.4) + clip(poly_d(d), poly([(46, -62), (12, -72), (-8, -67), (-20, -58)], "#fff", None, opacity=.22), line([(10, -72), (-10, -56)], "#a8512b", .8), line([(-24, -64), (-26, -52)], "#a8512b", .8))
    return p


def aircraft():
    d = "M46 -23C44 -30 34 -36 20 -38L-8 -37L-44 -31L-60 -29L-58 -26L-20 -14C0 -6.5 26 -5 38 -9C45 -12 47.4 -18 46 -23Z"
    p = line([(-10, -36), (-6, -55)], INK, 2) + line([(14, -37), (12, -55)], INK, 2)
    p += poly([(-60, -29), (-66, -50), (-57, -51), (-44, -32)], lin("#e8f0f3", "#a3b6bf"), INK, LINE)
    p += line([(-8, -8), (-12, .6)], INK, 2) + line([(28, -7), (30, .6)], INK, 2) + wheel(-13, 1.6) + wheel(30, 1.6)
    cockpit = "M44 -21C43 -29 33 -35 20 -36.4L-14 -35C-18 -30 -20 -24 -18 -16C0 -9 26 -8 40 -13Z"
    p += path(d, lin("#eef4f6", "#a9bdc6"), INK, LINE)
    hole = g(path(cockpit, "#6d7f89", INK, .9), opacity=1)
    front = path("M46 -23C47.4 -18 45 -12 38 -9C26 -5 0 -6.5 -20 -14L-18 -19C0 -12 26 -11 40 -16Z", lin("#ffffff", "#b4c6ce"), INK, .9)
    wing = poly([(26, -58), (-30, -56), (-32, -53.4), (24, -54.4), (30, -56.4)], lin("#ffffff", "#9fb4be"), INK, LINE)
    return p + hole, front + path("M44 -21C43 -28 36 -32.6 28 -35L25 -16Q36 -15 44 -21Z", "#7fa7ba", INK, .8, opacity=.55) + wing


def balloon_body(d, fill, box):
    return path(d, fill, INK, 1.4) + clip(d, oval(box[0], box[1], box[2], box[3], "#fff", None, opacity=.4))


def pingu():
    p = cords([(0, -58), (0, -58)], (-4, -34)) + cords([(0, -58)], (12, -34))
    d = "M0 -58C-20 -66 -31 -84 -31 -100C-31 -120 -17 -133 0 -133C17 -133 31 -120 31 -100C31 -84 20 -66 0 -58Z"
    p += path("M-3 -58L3 -58L4.6 -53.6L-4.6 -53.6Z", "#28357a", INK, 1.1)
    p += path(d, rad("#a9b1ff", "#6c78dc", "#26327a", at=(.62, .28), r=.85), INK, 1.5) + clip(d, oval(13, -119, 8, 6, "#fff", None, opacity=.55),
        path("M-34 -78Q0 -70 34 -112V-50H-34Z", "#131c55", None, opacity=.22))
    return p + circ(-9, -104, 2, "#0b0b10", None) + circ(12, -104, 2, "#0b0b10", None) + path("M-1 -97Q2 -99.6 5 -97Q3.6 -92.6 2 -92Q-.4 -92.8 -1 -97Z", "#f5d817", "#8b7606", .6) \
        + path("M-25 -90Q-28 -82 -23 -76", None, "#1a2359", 1.6) + path("M25 -90Q28 -82 23 -76", None, "#1a2359", 1.6)


def umbrella():
    p = path("M2 -31V-76M2 -31C2 -26 -6 -26 -6 -31", None, INK, 4) + path("M2 -31V-76M2 -31C2 -26 -6 -26 -6 -31", None, "#8a7446", 2)
    d = "M-42 -62C-36 -82 -18 -92 2 -92C22 -92 40 -82 46 -62C39 -66 33 -66 27 -61C20 -66 12 -66 3 -61C-5 -66 -14 -66 -21 -61C-28 -66 -35 -66 -42 -62Z"
    p += path(d, lin("#ec7d7f", "#b0292f", "#7d161c"), INK, 1.5)
    for q in ("M2 -92C-10 -84 -18 -74 -21 -61", "M2 -92C3 -82 3 -72 3 -61", "M2 -92C15 -84 24 -74 27 -61"):
        p += path(q, None, "#5f0f14", 1)
    return p + clip(d, path("M-40 -64Q-26 -88 0 -90Q-22 -78 -28 -62Z", "#fff", None, opacity=.28)) + line([(2, -92), (2, -96)], INK, 2.4)


def parachute():
    p = ""
    for x in (-40, -18, 6, 30, 46):
        p += line([(x, -86 + abs(x) * .1), (-7 if x < 5 else 12, -34)], INK, .9)
    d = "M-52 -84C-48 -104 -20 -114 6 -112C32 -110 52 -98 56 -80C50 -87 44 -88 38 -84C30 -91 20 -92 13 -87C4 -93 -7 -93 -14 -88C-22 -92 -32 -92 -38 -87C-43 -89 -48 -88 -52 -84Z"
    p += path(d, lin("#8fc7da", "#4d92aa", "#2d6478"), INK, 1.5)
    for q in ("M4 -112Q-12 -102 -14 -88", "M4 -112Q12 -102 13 -87", "M4 -112Q-30 -106 -38 -87", "M4 -112Q32 -104 38 -84"):
        p += path(q, None, "#24505f", .9)
    return p + clip(d, path("M-50 -86Q-36 -108 0 -110Q-30 -98 -40 -84Z", "#fff", None, opacity=.3))


def zeppelin():
    p = cords([(-20, -54), (22, -54)], (0, -34))
    p += poly([(-44, -72), (-66, -92), (-54, -93), (-34, -80)], STEEL_D, INK, 1.3) + poly([(-44, -66), (-66, -50), (-54, -48), (-32, -59)], STEEL_D, INK, 1.3)
    d = "M-58 -70C-40 -92 -4 -98 26 -92C44 -88 58 -78 64 -70C58 -62 44 -54 26 -51C-4 -46 -40 -50 -58 -70Z"
    p += path(d, lin("#f3a08c", "#cf5a41", "#8d3222"), INK, 1.5)
    seams = "".join(path(f"M{x} -100Q{x + 9} -70 {x} -42", None, "#7a2b1c", .8, opacity=.7) for x in range(-48, 56, 14)) + "".join(path(f"M-58 -70Q4 {y} 64 -70", None, "#7a2b1c", .8, opacity=.7) for y in (-112, -92, -48, -30))
    p += clip(d, path("M-58 -70Q4 -76 64 -70Q4 -62 -58 -70Z", "#f6f1ee", "#7a2b1c", .8), seams, path("M-50 -76Q0 -100 50 -82Q0 -90 -50 -76Z", "#fff", None, opacity=.35))
    return p + poly([(-58, -73), (-72, -71), (-72, -69), (-58, -67)], STEEL_D, INK, 1.2) + path("M-12 -49H16L12 -43H-8Z", STEEL, INK, 1.1)


def blade_blur(cx, cy, rx, ry, op=.45):
    return oval(cx, cy, rx, ry, lin(("0", "#d8dce0", op), (".5", "#8d9399", op * .55), ("1", "#d8dce0", op)), "#60656b", .6, stroke_opacity=.5)


def rotor(cx, cy, r, phase, blades, col, ry=3.4, still=False):
    """Seen edge-on: each blade is foreshortened by its angle."""
    p = "" if still else blade_blur(cx, cy, r, ry)
    order = sorted(range(blades), key=lambda i: math.sin(phase + 2 * math.pi * i / blades))
    for i in order:
        a = phase + 2 * math.pi * i / blades
        x, y = r * math.cos(a), ry * math.sin(a)
        w = 1.4 + abs(math.sin(a)) * 1.2
        p += poly([(cx, cy - .8), (cx + x * .96, cy + y - w), (cx + x, cy + y + w * .3), (cx + x * .9, cy + y + w), (cx, cy + .9)], col, INK, .9)
    return p


def spin_frames(draw, blades):
    step = 2 * math.pi / blades / 4
    return [draw(step * i, False) for i in range(4)] + [draw(.5, True)]


def fan(phase, still):
    green = lin("#c9d567", "#8a9a22", a=0)
    p = cords([(-13, -44), (15, -44)], (1, -31))
    p += oval(1, -45, 17, 4.6, green, INK, 1.3) + rect(-2.4, -60, 6.8, 14, lin("#a6b53a", "#6d7a14", a=0), INK, 1.2)
    p += rotor(1, -65, 33, phase, 3, STEEL, 4.2, still)
    return p + rect(-6, -69, 14, 8, green, INK, 1.2, 3) + oval(1, -69, 7, 1.8, "#d8e27d", INK, 1)


def propeller(phase, still):
    arm = lin("#8fce8a", "#3f8a42")
    p = "".join(path(q, None, INK, 5.6) + path(q, None, "#6db36a", 3) for q in ("M0 -52Q-16 -48 -18 -34", "M0 -52Q18 -48 20 -34"))
    p += path("M-15 -52L0 -60L15 -52L9 -45L-9 -45Z", arm, INK, 1.3) + rect(-2.2, -68, 4.4, 10, STEEL_D, INK, 1)
    return p + rotor(0, -69, 42, phase, 3, STEEL, 4.8, still) + oval(0, -70, 4.4, 1.9, "#b9e2b4", INK, 1)


def heli(phase, still, chopper=False):
    dark = OMEGA_BLACK if chopper else STEEL_D
    p = path("M-10 -46L-60 -53L-62 -50L-12 -38Z", dark, INK, 1.2)
    p += path("M-22 -43L-16 -54C-4 -57 14 -57 24 -52L34 -44L30 -38H-16Z", dark if chopper else lin("#c2c5c9", "#5d6066"), INK, 1.3)
    if chopper:
        p += path("M6 -53C18 -54 30 -49 38 -38L34 -31H4Z", lin(("0", "#dff1f8", .75), ("1", "#8fb7c8", .6)), INK, 1.1) + omega(-6, -41, 9)
    else:
        p += path("M-14 -52Q4 -56 22 -50L20 -48Q4 -52 -12 -49Z", "#fff", None, opacity=.4)
    p += cords([(-14, -40), (26, -40)], (4, -32)) if not chopper else line([(-14, -40), (-14, -33)], INK, 2.2) + line([(24, -38), (24, -31)], INK, 2.2)
    r = 8.4
    p += circ(-62, -52, r, "#c9cdd1" if still else blade_paint(), INK, 1.4, fill_opacity=.5)
    k = 5
    for i in range(k):
        a = phase * 1.6 + 2 * math.pi * i / k
        p += line([(-62, -52), (-62 + (r - 1.4) * math.cos(a), -52 + (r - 1.4) * math.sin(a))], "#4d5056", 1.7)
    p += circ(-62, -52, 2, "#e0e2e5", INK, .9)
    p += rect(-1, -66, 5, 10, STEEL_D, INK, 1.1)
    p += rotor(1.5, -67, 56 if not chopper else 62, phase, 4, lin("#e9ebee", "#9da1a7") if not chopper else lin("#7e8086", "#2e2f33"), 5.6, still)
    return p + oval(1.5, -68, 5, 2, "#d5d8dc" if not chopper else "#f2b51d", INK, 1.1)


def blade_paint():
    return rad("#e3e6ea", "#a8adb3")


def brick():
    p = poly([(-23, -48), (-18, -53), (27, -53), (22, -48)], "#c85a33", INK, 1.4) + poly([(22, -48), (27, -53), (27, -41), (22, -36)], "#6d2710", INK, 1.4)
    p += rect(-23, -48, 45, 12, lin("#b0431f", "#83300f"), INK, 1.4)
    return p + "".join(oval(x, y, 1, .6, "#5d1f0a", None, opacity=.7) for x, y in ((-15, -44), (-6, -40), (3, -45), (12, -41), (17, -45)))


craft_back, craft_front = aircraft()
GLIDERS = [
    ("kite", [kite()]), ("old-glider", [old_glider()]),
    ("hang-glider", [hang_glider(lin("#dff5fb", "#62b2cf"), "#d6eef6", "#2f7fb4")]), ("high-tech", [high_tech()]),
    ("ultralight-trike", [trike()]), ("ultralight-aircraft", [craft_back]), ("pingu-balloon", [pingu()]), ("umbrella", [umbrella()]),
    ("parachute", [parachute()]), ("zeppelin", [zeppelin()]), ("old-fan", spin_frames(fan, 3)), ("propeller", spin_frames(propeller, 3)),
    ("whirlybird-512", spin_frames(heli, 4)), ("the-brick", [brick()]),
    ("omeglider", [hang_glider(lin("#c9ccd1", "#6c7076", "#3f4247"), "#e4e6ea", "#38393d", True)]),
    ("the-chopper", spin_frames(lambda a, s: heli(a, s, True), 4)),
]
G_BOX = dict(w=152, h=148, anchor=(76, 140))
for i, (name, frames) in enumerate(GLIDERS):
    note = "; frames 0-3 loop while the propeller has fuel, frame 4 is stopped" if len(frames) > 1 else ""
    layer = "behind the body, with ultralight-aircraft-front over it" if name == "ultralight-aircraft" else "in front of the body and boost"
    part(f"player/glider/{name}.png", G_BOX["w"], G_BOX["h"], frames, f"glider {i + 1} in flight, drawn {layer}{note}",
          anchor=G_BOX["anchor"], scale=3)
part("player/glider/ultralight-aircraft-front.png", G_BOX["w"], G_BOX["h"], craft_front, "near side of glider 6, drawn over the body and boost",
      anchor=G_BOX["anchor"], scale=3)

# --- boosts ------------------------------------------------------------------------------------
# Strapped along the back: centre line y = -40, exhaust to the left at `layout.jet`.


def straps(*xs):
    return "".join(path(f"M{x - 1.4} -45.4Q{x + 2} -38 {x + .4} -31", None, STRAP, 2.2) for x in xs)


def propulsor(phase, spinning=True):
    p = rect(-13, -41.6, 20, 3.6, STEEL, INK, 1) + rect(-2, -46, 21, 12, lin("#ffe15e", "#c79a0c"), INK, 1.3, 4)
    p += path("M1 -43.6H16", None, "#fff", 1.4, opacity=.6)
    h = 15 * abs(math.cos(phase))
    blades = (oval(-15, -39.8, 2.2, 15, lin(("0", "#d9dce0", .5), ("1", "#8d9399", .5), a=0), "#60656b", .6) if spinning else "")
    blades += poly([(-16.6, -40), (-15.8, -40 - h - 1), (-13.6, -40 - h + 1), (-13.4, -40), (-14.2, -40 + h + 1), (-16.4, -40 + h - 1)], STEEL_D, INK, 1.1)
    return p + blades + circ(-15, -39.8, 2, "#d8dade", INK, .9) + straps(6)


def tube(x0, x1, y, h, fill, sw=1.2, r=2):
    return rect(x0, y - h / 2, x1 - x0, h, fill, INK, sw, r)


def sugar():
    return tube(-17, 16, -40, 5.4, STEEL) + rect(-24, -44, 10, 8, lin("#f4f5f7", "#9a9da3"), INK, 1.2, 2) + rect(-26, -43, 3, 6, "#5a5d62", INK, 1) \
        + path("M16 -42.7Q22 -40 16 -37.3Z", STEEL, INK, 1.1) + line([(-14, -41.3), (14, -41.3)], "#fff", 1, opacity=.8) + straps(-6, 8)


def pulse():
    d = "M-22 -44.6L-8 -45.6C6 -46.6 20 -43 28 -40C20 -36.8 6 -33.6 -8 -34.6L-22 -35.4Z"
    fins = poly([(-20, -44), (-30, -51), (-26, -52), (-10, -45.4)], "#d8241c", INK, 1.2) + poly([(-20, -36), (-30, -31), (-25, -30), (-10, -34.8)], "#a5130d", INK, 1.2)
    return fins + rect(-26, -43, 5, 6, "#4b4d52", INK, 1) + path(d, STEEL, INK, 1.3) + path("M-16 -42.6Q8 -44 22 -40.6", None, "#fff", 1.4, opacity=.7) + rect(-14, -45.4, 3, 11, "#d8241c", INK, .9) + straps(2)


def ramjet(body, stripe, nozzle, badge=False):
    d = "M-24 -46.5L-10 -50.5H12L24 -46V-34.5L12 -31.5H-10L-24 -35.5Z"
    p = poly([(-24, -46), (-32, -48), (-32, -34), (-24, -36)], nozzle, INK, 1.3)
    p += path(d, body, INK, 1.4) + clip(poly_d([(-24, -46.5), (-10, -50.5), (12, -50.5), (24, -46), (24, -34.5), (12, -31.5), (-10, -31.5), (-24, -35.5)]),
                                       rect(-24, -43.4, 48, 5, stripe, None) if stripe else "", path("M-24 -47Q0 -52 24 -46V-49H-24Z", "#fff", None, opacity=.35))
    p += poly([(24, -46), (29, -43), (29, -37), (24, -34.5)], "#3d3f43", INK, 1.2)
    p += rect(-7, -52.6, 14, 3.4, "#54575c", INK, 1)
    return p + (omega(0, -37, 11) if badge else "")


def balloon(size, color, badge=False):
    """Deflates from size 1 to 0 as the fuel runs out."""
    rx, ry = 5 + 15 * size, 3 + (6.5 if not badge else 13) * size
    cy = -34 - ry
    x0 = -8
    d = f"M{x0 - 4} {n(cy + ry * .12)}C{x0 - 2} {n(cy - ry * 1.2)} {n(x0 + rx * 2.1)} {n(cy - ry * 1.35)} {n(x0 + rx * 2.2)} {n(cy)}C{n(x0 + rx * 2.1)} {n(cy + ry * 1.35)} {x0 - 2} {n(cy + ry * 1.2)} {x0 - 4} {n(cy - ry * .12)}Z"
    p = poly([(x0 - 3, cy), (x0 - 9, cy - 2.8), (x0 - 9, cy + 2.8)], "#2c8d2c" if not badge else "#1c1c1e", INK, 1.1)
    p += path(d, color, INK, 1.3) + clip(d, oval(x0 + rx * 1.4, cy - ry * .55, rx * .5, ry * .22, "#fff", None, opacity=.6))
    if size < .35:
        p += "".join(curve([(x0 + 2 + i * 4, cy - 2), (x0 + 4 + i * 4, cy + 1.6)], INK, .6) for i in range(3))
    if badge and size > .3:
        p += omega(x0 + rx * 1.05, cy + 5 * size, 15 * size)
    return p + straps(0, 10 * size + 3)


def canned():
    d = "M-19 -42.6C-16 -47 -12 -47.4 -8 -47.4H21V-32.6H-8C-12 -32.6 -16 -33 -19 -37.4Z"
    return rect(-24, -42.4, 5, 4.8, "#55585d", INK, 1.1) + path(d, lin("#8b8e94", "#fafbfc", "#a4a7ad", "#e1e3e6", "#777a80"), INK, 1.3) + oval(21, -40, 2, 7.4, "#c5c8cc", INK, 1.1) + straps(-3, 12)


def firework(fuse):
    p = line([(-42, -36), (2, -36)], INK, 3.2) + line([(-42, -36), (2, -36)], "#6b5233", 1.5)
    p += tube(-14, 16, -41.4, 10, lin("#ff7d72", "#d51c14", "#7f0a07")) + poly([(14, -50.5), (30, -41.4), (14, -32.3)], lin("#ff8d80", "#b01510"), INK, 1.3)
    p += line([(-10, -44), (12, -44)], "#fff", 1.3, opacity=.5)
    end = (-14 - 12 * fuse, -41 + 4 * fuse * fuse)
    if fuse > 0:
        p += curve([(-14, -41.4), (-14 - 6 * fuse, -44.5), end], INK, 1.5)
    return p + straps(6), end


def cruise():
    d = "M-14 -46H6V-34H-14Z"
    p = rect(-24, -45, 11, 10, "#3a3b3f", INK, 1.2) + "".join(line([(-23, y), (-14, y)], "#75777c", .8) for y in (-42.6, -40, -37.4))
    p += poly([(-24, -45), (-34, -53), (-28, -54), (-15, -46)], lin("#ff9a4a", "#c25a10"), INK, 1.2) + poly([(-24, -35), (-34, -28), (-28, -27), (-15, -34)], lin("#e07a28", "#94420a"), INK, 1.2)
    p += path(d, STEEL, INK, 1.2) + path("M6 -46.4C16 -46.4 28 -43.4 36 -40C28 -36.6 16 -33.6 6 -33.6Z", lin("#ffa46a", "#e0551c", "#9c300a"), INK, 1.3) + path("M8 -44Q20 -43.6 30 -40.8", None, "#fff", 1.4, opacity=.55)
    return p + straps(-5)


def bundle(body, hole, used, cap=None, cells=None, badge=False):
    """Four tubes fired one after the other; spent ones are scorched and open."""
    p = ""
    for i in range(4):
        y = -50.6 + i * 5.2
        spent = i < used
        p += tube(-15 + i * .8, 17 + i * .8, y, 5.4, lin("#77706c", "#3c3735", "#1f1c1b") if spent else body, 1.1)
        if cap and not spent:
            p += poly([(16.6 + i * .8, y - 2.8), (24 + i * .8, y), (16.6 + i * .8, y + 2.8)], cap, INK, 1)
        if cells and not spent:
            p += rect(-9 + i * .8, y - 1.5, 9, 3, cells, "#3d4c10", .6) + rect(4 + i * .8, y - 1.5, 9, 3, cells, "#3d4c10", .6)
        p += rect(-19 + i * .8, y - 2, 4.4, 4, "#1c1c1e" if spent else hole, INK, .9)
        if not spent:
            p += line([(-13 + i * .8, y - 1.4), (15 + i * .8, y - 1.4)], "#fff", .9, opacity=.4)
    if badge:
        p += circ(1, -42.6, 6, "#1d1d20", INK, 1) + omega(1, -39.4, 9)
    return p + straps(-10, 12)


BOOSTS = [
    ("propulsor", [propulsor(i * math.pi / 4) for i in range(4)] + [propulsor(.5, False)], (-18, -40), "frames 0-3 spin while thrusting, 4 is stopped"),
    ("sugar-rocket", [sugar()], (-26, -40), ""), ("pulse-jet", [pulse()], (-26, -40), ""),
    ("thor-ramjet", [ramjet(lin("#ff6a5e", "#cf1b12", "#7c0905"), "#f7f2f1", "#5d6066")], (-32, -41), ""),
    ("air-balloon", [balloon(s, lin("#c4f5c0", "#5fd35c", "#2f9e2e")) for s in (1, .8, .6, .4, .15)], (-17, -40), "frames 0-4 deflate with the fuel left"),
    ("canned-air", [canned()], (-24, -40), ""),
    ("rocket-firework", [firework(f)[0] for f in (1, .75, .5, .25, 0)], (-14, -41), "frames 0-4 burn the fuse down over boost frames 2-85, then thrust"),
    ("cruise-missile", [cruise()], (-24, -40), ""),
    ("whistle-rocket", [bundle(lin("#ff7468", "#d3201a", "#8a0f0b"), "#6b5233", u, "#d3201a") for u in range(5)], (-18, -43), "frame = stages already fired, 0-4"),
    ("auxiliary-boosters", [bundle(STEEL, "#7b7e84", u, None, "#a6cf2f") for u in range(5)], (-18, -43), "frame = stages already fired, 0-4"),
    ("lift-off", [bundle(lin("#f7f8f9", "#b7bac0"), "#46484c", u, "#e0551c") for u in range(5)], (-18, -43), "frame = stages already fired, 0-4"),
    ("omega-drive", [ramjet(OMEGA_BLACK, None, "#75787e", True)], (-32, -41), ""),
    ("balloon-mkii", [balloon(s, rad("#77777b", "#2b2b2e", "#0b0b0c", at=(.6, .25), r=.9), True) for s in (1, .8, .6, .4, .15)], (-17, -48), "frames 0-4 deflate with the fuel left"),
    ("solid-booster", [bundle(lin("#5c5d61", "#1f1f22"), "#8b8e94", u, None, "#a6cf2f", True) for u in range(5)], (-18, -43), "frame = stages already fired, 0-4"),
]
for i, (name, frames, jet, note) in enumerate(BOOSTS):
    lay = {"jet": [jet[0], jet[1] + DY]}
    if "stages" in note:
        lay["jets"] = [[-19, round(-50.6 + k * 5.2 + DY, 1)] for k in range(4)]
    if name == "rocket-firework":
        lay["fuse_tip"] = [[round(firework(f)[1][0], 1), round(firework(f)[1][1] + DY, 1)] for f in (1, .75, .5, .25, 0)]
    part(f"player/boost/{name}.png", 96, 84, frames, f"boost {i + 1} in flight, drawn over the body" + (f"; {note}" if note else ""),
          anchor=(52, 78), scale=4, layout=lay)
