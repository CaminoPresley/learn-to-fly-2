"""Particles, flames, smoke and splashes. Sizes are those at 100 % scale in effects.rs."""
import math

from artkit import *

# --- thrown bits -------------------------------------------------------------------------------


def snow_clod(seed):
    """`snow_part`, 24 px high; also falls across the screen at up to 3x when The Wall breaks."""
    p = ring(0, 0, 13.5, 11, 9, .17, seed, seed * 31)
    d = smooth_d(p)
    r = rng(seed)
    dents = "".join(oval(r.uniform(-7, 7), r.uniform(-5, 6), r.uniform(1.6, 3.4), r.uniform(1, 2), "#c3cedb", None, opacity=.6) for _ in range(5))
    return path(d, rad("#ffffff", "#f7fafd", "#c6d3e0", at=(.36, .28), r=.85), "#9fb2c3", .8) + clip(d, dents, oval(-5, -5.5, 5.4, 3, "#fff", None, opacity=.9))


asset("effects/snow-part.png", 32, 28, [snow_clod(s) for s in (3, 8, 12, 17, 29)], "`snow_part` 1-5, also the chunks that fall when The Wall dies",
      anchor=(16, 14), scale=6)


def rock_bit():
    p = ring(0, 0, 11, 9, 8, .2, 5, 12)
    d = poly_d(p)
    return path(d, rad("#a1968b", "#554a42", at=(.34, .26), r=.9), INK, 1.4) + clip(d, poly([(-14, -12), (6, -12), (2, -3), (-5, 0), (-14, 2)], "#c4bab0", None, opacity=.7),
                                                                                       line([(2, -3), (5, 8)], "#3f3731", .9), line([(-5, 0), (2, -3)], "#3f3731", .9))


asset("effects/rock-part.png", 28, 24, rock_bit(), "`rock_part` from the Snow Hill", anchor=(14, 12), scale=4)
asset("effects/snowman-carrot.png", 16, 8, path("M-6.4 -2.4C-7.4 0 -7 1.6 -5.6 2.6C0 2.2 4 1.4 7 .2C4 -1.4 -1 -2.6 -6.4 -2.4Z", lin("#ffac33", "#e2700c"), INK, .8)
      + line([(-3, -2), (-2.4, 0)], "#b9560a", .5) + line([(0, 1.8), (.4, .2)], "#b9560a", .5), "`snowman_carrot`", anchor=(8, 4), scale=6)
asset("effects/snowman-hat.png", 32, 18, path("M-14 1.2C-9 1.6 -7.6 .6 -7.2 -1L-6.6 -5.8C-2 -6.6 3 -6.4 7 -5L7.6 1C10 3 12 3.4 14 4C12 5.6 7 5 2 4.4C-4 3.8 -12 3.4 -14 1.2Z", lin("#d9bd7c", "#8f7440", a=20), INK, .9)
      + path("M3.4 -5.6L6.6 -4.6L7.2 1.2Q5 2.6 2.8 .6Z", "#4a3a1a", None) + path("M-7.2 -.6Q0 2.6 7.4 1.2", None, "#5d4a22", 1), "`snowman_hat`, as worn in obstacles/snowman.png", anchor=(16, 9), scale=6)
asset("effects/can-pin.png", 16, 12, circ(-2.6, 0, 3.8, None, INK, 2.4) + circ(-2.6, 0, 3.8, None, "#d6d9dd", 1.2) + line([(1, 0), (6, -1.2)], INK, 2.2) + line([(1, 0), (6, -1.2)], "#d6d9dd", 1)
      + line([(1, .6), (6, 1.8)], INK, 1.8) + line([(1, .6), (6, 1.8)], "#d6d9dd", .8), "`player_boost6_pin`: safety pin of the Canned Air", anchor=(8, 6), scale=6)


def liftoff_part(k):
    y = (-1) ** k * .3
    return rect(-17, -2.8 + y, 31, 5.6, lin("#77706c", "#3c3735", "#1f1c1b"), INK, 1.1, 2) + rect(-21, -2 + y, 4.6, 4, "#1c1c1e", INK, .9) \
        + path(f"M-4 {-2.6 + y}l3 5.2M4 {-2.6 + y}l3 5.2", None, "#e0551c", 1.4) + poly([(14, -2.8 + y), (21, y), (14, 2.8 + y)], "#8d3a18", INK, 1)


asset("effects/liftoff-part.png", 46, 12, [liftoff_part(k) for k in range(4)], "`player_boost11_part1-4`: burnt-out Lift-Off stage falling away", anchor=(23, 6), scale=4)
asset("effects/bubble.png", 20, 20, circ(0, 0, 8.4, rad(("0", "#ffffff", .05), (".7", "#dff5ff", .18), ("1", "#c2ebff", .6), r=.5), "#e9f8ff", 1, stroke_opacity=.85)
      + path("M-5.6 -2.4A6.2 6.2 0 0 1 -1 -6", None, "#fff", 1.7) + circ(3.6, 3.8, .9, "#fff", None, opacity=.8), "`bubble`, under water", anchor=(10, 10), scale=4)

# --- bursts ------------------------------------------------------------------------------------


def plume(fill, edge, seed, spray, w=46, h=100, fingers=7):
    """Fan of jets growing up from (0, 0)."""
    r = rng(seed)
    out = ""
    for layer, (k, col) in enumerate(((1, fill[0]), (.78, fill[1]), (.5, fill[2]))):
        p = [(-w * .3 * k, 0)]
        for i in range(fingers):
            t = i / (fingers - 1) * 2 - 1
            lean = t * w * .92 * k + r.uniform(-3, 3)
            tall = h * k * (1 - .5 * t * t) * r.uniform(.74, 1)
            p += [(lean - 3.6 * k, -tall * .78), (lean + r.uniform(-1, 1), -tall), (lean + 3.6 * k, -tall * .8)]
            if i < fingers - 1:
                nx = (t + 1 / (fingers - 1)) * w * .66 * k
                p.append((nx, -h * k * r.uniform(.34, .5)))
        p.append((w * .3 * k, 0))
        out += blob(p, col, edge if layer == 0 else None, 1, tension=.42)
    for _ in range(spray):
        t = r.uniform(-1, 1)
        out += circ(t * w * 1.05, -h * (1.02 - .42 * t * t) * r.uniform(.72, 1.05), r.uniform(.9, 3), fill[0], edge, .6)
    return out


asset("effects/snow-boom.png", 116, 120, plume((lin("#ffffff", "#d3e0eb"), "#eef4f9", "#ffffff"), "#a9bccb", 4, 24), "`snow_boom`: base at the anchor, grows up; the game scales x and y",
      anchor=(58, 112), scale=3)
asset("effects/splash.png", 116, 120, plume((lin("#e9f8ff", "#58abd9"), "#a4dbf3", "#e4f7ff"), "#3b8dbf", 9, 30, w=42), "`splash`: base at the anchor, grows up; the game scales x and y",
      anchor=(58, 112), scale=3)


def pile(t, back):
    """Heap shoved along by a sliding player: 30 to 210 px wide over 1500 frames."""
    w, h = 30 + 180 * t, 9 + 34 * t ** .8
    r = rng(40)
    k = 9
    top = [(-w * .5, 1.5)]
    for i in range(1, k):
        u = i / k
        top.append((-w * .5 + w * u, -h * (math.sin(math.pi * u ** .68) ** 1.1) * r.uniform(.86, 1.08)))
    top.append((w * .5, 1.5))
    d = smooth_d(top, False) + "Z"
    art = rough(path(d, lin("#ffffff", "#f4f8fb", "#cbd9e5"), "#a9bccb", 1), freq=.05, amount=.2, seed=3)
    for i in range(3 + int(6 * t)):
        art += at(r.uniform(-w * .55, w * .55), -r.uniform(0, 3), snow_clod(50 + i), s=r.uniform(.16, .3) * (1 + t))
    return at(0, 0, art, sx=-1 if back else 1)


for name, back in (("snow-piling", False), ("snow-piling-backward", True)):
    asset(
        f"effects/{name}.png", 240, 62, [at(0, 12, pile(i / 7, back)) for i in range(8)],
        f"`{name.replace('-', '_')}`: frame = growth (1..1500) / 1500 * 7; the art already sits on the snow line", anchor=(120, 46), cols=2, scale=3)

# --- fire and smoke ----------------------------------------------------------------------------


def puff(t, seed, tones, grow):
    """One frame of a puff's life, t from 0 to 1. Lobes spread, thin out and break into wisps."""
    r = rng(seed)
    size = 16 + grow * t ** .55
    op = 1 if t < .3 else max(0, 1 - ((t - .3) / .7) ** 1.3)
    k = min(len(tones) - 1.001, t * (len(tones) - 1) * 1.15)
    core, mid, rim = tones[int(k + .5)]
    lobes = []
    for i in range(9):
        a = 2 * math.pi * i / 9 + r.uniform(-.25, .25)
        far = size * (.42 + .3 * t) * r.uniform(.75, 1.1)
        lobes.append((far * math.cos(a), far * math.sin(a), size * r.uniform(.4, .58) * (1 - .4 * t)))
    lobes.append((0, 0, size * .62 * (1 - .75 * t)))
    out = "".join(circ(x, y, q + 1.6, rim, None) for x, y, q in lobes)
    out += "".join(circ(x - 1, y - 1.4, q, mid, None) for x, y, q in lobes)
    out += "".join(circ(x * .82 - q * .18, y * .82 - q * .24, q * .62 * (1 - .4 * t), core, None) for x, y, q in lobes)
    return g(out, opacity=round(op, 3))


PUFFS = {
    "fire": ([("#fff3b0", "#ffc736", "#f0801a"), ("#ffd75a", "#ff9a24", "#d9500f"), ("#ffa63c", "#e8641a", "#8f2f0d"), ("#8d6a5a", "#5d4a44", "#3b302d")], 20,
             "`explosion_puff_1`: fire trail of an explosion"),
    "yellow-smoke": ([("#fffbe0", "#ffe98a", "#e8b93c"), ("#fff2b4", "#f4cf63", "#c79a35"), ("#e9dcae", "#c9b684", "#97865c")], 26, "`explosion_puff_2`"),
    "white-smoke": ([("#ffffff", "#f1f3f5", "#c3c8cd"), ("#fbfcfd", "#dfe3e7", "#afb5bb"), ("#eceff1", "#cbd0d5", "#a1a7ad")], 30, "`explosion_puff_3`"),
}
for i, (name, (tones, grow, use)) in enumerate(PUFFS.items()):
    asset(f"effects/{name}.png", 104, 104, [puff(j / 11, 70 + i, tones, grow) for j in range(12)], use + "; 12 frames over the 60 ticks it lives", anchor=(52, 52), cols=4)

# --- exhaust -----------------------------------------------------------------------------------


def flame(length, width, seed, outer, inner, core, wild=.12):
    """Points left, the nozzle at (0, 0)."""
    r = rng(seed)

    def tongue(k, spikes):
        up, dn = [], []
        for i in range(1, spikes + 1):
            u = i / (spikes + 1)
            half = width * k * .5 * (1 - u ** 1.7) * (1.14 if i % 2 else .82) * r.uniform(1 - wild, 1 + wild)
            up.append((-length * k * u, -half))
            dn.append((-length * k * (u + .04), half))
        return [(0, -width * .36 * k)] + up + [(-length * k * r.uniform(1 - wild, 1), r.uniform(-1, 1) * width * wild)] + dn[::-1] + [(0, width * .36 * k)]

    return blob(tongue(1, 4), outer, None, tension=.55) + blob(tongue(.72, 3), inner, None, tension=.55) + blob(tongue(.42, 2), core, None, tension=.55)


HOT = (lin("#ff7a18", "#f03c0c"), "#ffb52a", "#fff6c4")
FLAMES = {
    "sugar": (26, 9, HOT, "Sugar Rocket (150-210 % per the script; already included here)"),
    "pulse": (46, 12, HOT, "Pulse Jet"),
    "ramjet": (62, 17, (lin("#ff6a14", "#e02f0a"), "#ffa31f", "#fff3b8"), "Thor Ramjet"),
    "omega": (78, 21, (lin("#5a2fe0", "#2b1a9a"), "#7fb4ff", "#f2fbff"), "Omega Drive"),
    "stage": (30, 7, HOT, "one burning stage of boosts 9, 10, 11 and 14 at layout.jets"),
    "firework": (34, 10, (lin("#ffcf3a", "#ff8a1c"), "#ffe98a", "#ffffff"), "Rocket Firework"),
    "missile": (58, 14, (lin("#ff7a18", "#e8380c"), "#ffc040", "#fffbe0"), "Cruise Missile"),
}
for name, (length, width, tones, use) in FLAMES.items():
    asset(f"effects/flame-{name}.png", length + 12, width + 8, [flame(length, width, s, *tones) for s in (1, 2, 5, 9)], use + ": place the anchor at the boost's layout.jet and loop the 4 frames",
          anchor=(length + 6, width / 2 + 4), scale=4)


def air_jet(seed):
    r = rng(seed)
    out = ""
    for i in range(9):
        u = (i + r.uniform(0, .8)) / 9
        q = 2.2 + 6.5 * u
        out += circ(-46 * u - 2, r.uniform(-1, 1) * 6.5 * u, q, rad("#ffffff", ("1", "#dcebf5", .25), r=.55), None, opacity=round(.85 * (1 - u * .8), 2))
    return out


asset("effects/air-jet.png", 64, 34, [air_jet(s) for s in (1, 2, 3, 4)], "air rushing out of the Air Balloon, Balloon Mk.II and Canned Air: anchor at layout.jet", anchor=(58, 17), scale=3)


def spark(seed):
    r = rng(seed)
    out = circ(0, 0, 3.6, rad(("0", "#fff6c0", .95), ("1", "#ff9a1a", 0), r=.5), None)
    for i in range(7):
        a = 2 * math.pi * i / 7 + r.uniform(-.3, .3)
        q = r.uniform(3, 7)
        out += line([(1.2 * math.cos(a), 1.2 * math.sin(a)), (q * math.cos(a), q * math.sin(a))], "#ffd24a", .9) + circ(q * math.cos(a), q * math.sin(a), .6, "#fff", None)
    return out


asset("effects/fuse-spark.png", 18, 18, [spark(s) for s in (1, 2, 3, 4)], "burning fuse of the Rocket Firework and the Ka-Boom! Box: follow layout.fuse_tip", anchor=(9, 9), scale=5)
asset("effects/speed-line.png", 100, 3, rect(-100, -1.5, 100, 3, lin(("0", "#fff", 0), ("1", "#fff", .8), a=0), None), "faint streak, stretch in x", anchor=(100, 1.5))
asset("effects/mouse-guide.png", 100, 12, line([(4, 0), (88, 0)], "#ffffff", 1.6, stroke_dasharray="5 5", opacity=.75) + poly([(88, -4.6), (98, 0), (88, 4.6)], "#ffffff", None, opacity=.85),
      "`mouse_control_guide`: starts at the player, points at the cursor, stretched in x", anchor=(0, 6))


def supply_box():
    w = lin("#c69a5e", "#87603a")
    p = rect(-19, -13, 38, 28, w, INK, 1.8, 1.5) + "".join(line([(-18, y), (18, y)], "#6b4a2b", 1) for y in (-4, 5))
    p += rect(-20.5, -14.5, 6, 31, lin("#d8b077", "#93693f"), INK, 1.4, 1) + rect(14.5, -14.5, 6, 31, lin("#d8b077", "#93693f"), INK, 1.4, 1)
    p += circ(0, 1, 8.4, "#f4efe4", INK, 1.2) + text(0, 6.2, "?", 15, "black", "#c2281f", "middle")
    d = "M-34 -52C-32 -78 -14 -88 0 -88C14 -88 32 -78 34 -52C28 -57 20 -57 12 -52C6 -56 -6 -56 -12 -52C-20 -57 -28 -57 -34 -52Z"
    lines = "".join(line([(x, -53), (sx, -14)], INK, 1) for x, sx in ((-33, -17), (-12, -6), (12, 6), (33, 17)))
    c = path(d, lin("#ffffff", "#c9d3da"), INK, 1.7) + clip(d, path("M-12 -50C-14 -72 -6 -86 0 -88C6 -86 14 -72 12 -50Z", "#e1433a", None), path("M-12 -52C-14 -72 -6 -86 0 -88M12 -52C14 -72 6 -86 0 -88", None, INK, 1))
    return lines + c + p


asset("effects/supply-box.png", 80, 116, supply_box(), "`secretSupplyBox`, drifting down on a parachute", anchor=(40, 94), scale=3)
asset("effects/ice-chip.png", 26, 20, [poly(wobble(p, .8, i), lin("#ffffff", "#a8cfe0"), "#7ea7b8", 1) + line([p[0], p[2]], "#fff", 1, opacity=.8) for i, p in enumerate((
    [(-9, 3), (-3, -7), (8, -3), (5, 6)], [(-7, -4), (4, -7), (9, 2), (-2, 6)], [(-10, 0), (0, -5), (10, 1), (1, 5)]))], "flying ice for the iceberg, The Wall and the destruction meter", anchor=(13, 10), scale=5)
asset("effects/planet-particle.png", 30, 26, [at(0, 0, path(poly_d(ring(0, 0, 12, 10, 8, .24, s, s * 9)), lin(a, b, a=60), "#3a1206", 1.2) + clip(poly_d(ring(0, 0, 12, 10, 8, .24, s, s * 9)),
      path("M-14 3L-4 6L4 2L14 8V14H-14Z", "#ff9a2a", None, opacity=.9))) for s, a, b in ((3, "#5d7f4c", "#2f4a2a"), (6, "#8a6a4c", "#4a3423"), (9, "#4a86b8", "#23507a"), (12, "#b7b0a6", "#6c645b"))],
      "`planetCrusher_particle`: pieces thrown off the breaking planet", anchor=(15, 13), scale=4)


def shockwave(t):
    q = 14 + 118 * t
    return circ(0, 0, q, None, "#ffffff", 13 * (1 - t) + 1, opacity=round(.8 * (1 - t), 2)) + circ(0, 0, q * .9, None, "#ffd98a", 5 * (1 - t) + .5, opacity=round(.6 * (1 - t), 2))


asset("effects/shockwave.png", 290, 290, [shockwave(i / 5) for i in range(6)], "ring for the big explosions", anchor=(145, 145), cols=3, scale=1)
