"""Backdrops and actors of the cutscenes, plus their storyboards (SCENES) for the index."""
import cast
from artkit import *
from draw_menu import bed, patient, peak, snowfield
from draw_world import cloud
from uikit import *

LAMP = "#fff2c4"

# --- actors ------------------------------------------------------------------------------------


def walker(name, use, k=8, **kw):
    s = 1.35
    asset(f"scenes/{name}.png", 170, 160, [at(0, 0, cast.penguin_side(step=i, wing=8 * math.sin(2 * math.pi * i / 8), **kw), s=s) for i in range(k)], use + "; loop, one sound step every 4 frames", anchor=(78, 150), cols=4)


walker("penguin-walk", "the penguin walking right; mirror it to walk left")
walker("penguin-walk-angry", "walking right, furious", mood="angry")


def pusher(i, load):
    t = 2 * math.pi * i / 8
    p = at(-62, 0, cast.penguin_side(step=i, wing=84 + 3 * math.sin(t), lean=9, mood="angry" if load == "chest" else "calm"), s=1.3)
    if load == "dummy":
        cargo = at(40, -9, cast.dummy(), r=-6, s=1.05) + at(40, 2, rect(-62, -10, 124, 9, WOOD_PAINT, INK, 2.4, 2) + line([(-60, -6), (60, -6)], "#53402f", 1.2))
    else:
        cargo = at(50, 0, chest(0), s=.95)
    return at(0, 0, p) + at(0, .8 * math.sin(2 * t), cargo)


WOOD_PAINT = lin("#a3896a", "#6b5140")
STEEL = lin("#f2f3f5", "#8d9096", "#d3d5d9", "#6d7077")


def chest(lid_open):
    p = ""
    if lid_open:
        p += path("M-74 -62L-66 -112Q0 -128 66 -112L74 -62Z", lin("#4a2f1b", "#2a190d"), INK, 3)
    p += path("M-74 -62H74V0H-74Z", lin("#a56f42", "#67401f"), INK, 3) + "".join(line([(-73, y), (73, y)], "#4b301a", 1.4) for y in (-42, -21))
    if not lid_open:
        p += path("M-78 -60V-78Q-76 -104 -50 -106H50Q76 -104 78 -78V-60Z", lin("#b98049", "#744923"), INK, 3)
    for x in (-60, 46):
        p += rect(x, -62, 14, 62, lin("#ffe07a", "#b8801a"), INK, 2) + ("" if lid_open else path(f"M{x} -62V-104H{x + 14}V-62Z", lin("#ffe07a", "#b8801a"), INK, 2))
    return p + rect(-14, -72, 28, 28, lin("#ffe07a", "#b8801a"), INK, 2.4, 4) + circ(0, -61, 4, INK, None) + rect(-1.8, -60, 3.6, 10, INK, None)


asset("scenes/penguin-push-dummy.png", 260, 170, [pusher(i, "dummy") for i in range(8)], "pushes the dummy on its plank to the right", anchor=(150, 156), cols=4)
asset("scenes/penguin-push-chest.png", 280, 170, [pusher(i, "chest") for i in range(8)], "pushes the chest to the right", anchor=(150, 156), cols=4)
asset("scenes/chest.png", 190, 140, [chest(0), chest(1)], "frames closed, open", anchor=(95, 134))
asset("scenes/penguin-back.png", 150, 160, at(0, 0, cast.penguin_back(), s=1.35), "seen from behind, at the desk", anchor=(75, 150))
asset("scenes/penguin-back-type.png", 170, 160, [at(0, 0, cast.penguin_back() + "".join(at(s * 38, -44 + d * s * f, path("M-9 -18C4 -20 10 -8 8 6C6 14 -4 14 -8 4Z", "#4d4d4e", "#262627", 2.4), sx=s) for s, d in ((-1, 3), (1, 3))), s=1.35) for f in (-1, 1)], "typing", anchor=(85, 150))


def closeup(mood, look=(0, 0), beak="shut", sweat=False):
    p = at(0, 214, cast.penguin(True, mood, look, beak=beak, feet=False, sw=1.9), s=4.4)
    if mood == "angry":
        p += "".join(at(x, y, path("M-14 -4Q-2 -2 -2 -14M2 -14Q2 -2 14 -4M14 4Q2 2 2 14M-2 14Q-2 2 -14 4", None, "#e8352b", 6), r=8) for x, y in ((118, -176),))
    return p + (path("M112 -140C122 -124 128 -114 122 -106C116 -100 106 -104 106 -114C106 -122 110 -130 112 -140Z", lin("#e9f8ff", "#7cc4e4"), INK, 2) if sweat else "")


FACES = [("calm", closeup("calm")), ("shock", closeup("wide", beak="open", sweat=True)), ("angry", closeup("angry")), ("down", closeup("sad", (0, 2.4)))]
asset("scenes/penguin-closeup.png", 420, 460, [f for _, f in FACES], "head and shoulders; stands on the bottom of the stage", anchor=(210, 246), cols=2, scale=1.5, layout={"frames": [n_ for n_, _ in FACES], "stage": [320, 266]})


def stuck(f):
    """Head first in the snow, feet in the air."""
    p = at(0, 6, cast.penguin(False, "calm", wings="down", feet=True), r=180 + 5 * f, s=1.15)
    d = "M-90 -120H90V-28Q40 -44 0 -30T-90 -26Z"
    return clip(d, at(0, -6, at(0, -112, cast.penguin(False, "calm", wings="out", feet=True), r=180 + 4 * f, s=1.15))) + path("M-84 4Q-70 -34 -40 -30Q-8 -44 14 -34Q48 -44 66 -22Q82 -10 90 4Z", lin("#ffffff", "#f3f7fa"), None) + path("M-80 -4Q-66 -34 -40 -30Q-8 -44 14 -34Q48 -44 66 -22Q78 -14 86 -2", None, "#a9bccb", 1.6)


asset("scenes/penguin-stuck.png", 200, 150, [stuck(f) for f in (-1, 1)], "after the crash of the first game: head first in the snow, kicking", anchor=(100, 142))
asset("scenes/penguin-glide.png", 250, 210, [at(0, 34, cast.penguin(True, "calm", (0, -1), "out" if f else "up", feet=True), r=74, s=1.2) for f in (0, 1)], "flying free, two wing positions", anchor=(100, 96))

# --- backdrops ---------------------------------------------------------------------------------


def ice_field():
    from draw_world import BERG, BERG_FILL
    p = rect(0, 0, 900, 480, lin((0, "#5f7f9c"), (.7, "#c3d3df"), (1, "#e8eff4")), None)
    p += g(peak(120, 356, 150, 90, 3) + peak(800, 356, 150, 100, 8), opacity=.55)
    p += at(560, 330, path(poly_d(BERG), BERG_FILL, "#8aa7b5", 4), s=.62)
    # the hole he left behind
    p += at(500, 246, path("M-24 40C-34 0 -26 -44 0 -46C26 -44 34 0 24 40Q0 48 -24 40Z", "#46606f", "#2f434f", 2) + path("M-26 -8L-52 -24L-30 8ZM26 -8L52 -24L30 8Z", "#46606f", "#2f434f", 2), r=-14)
    from draw_world import crack
    r = rng(5)
    p += "".join(crack(500 + 30 * math.cos(a), 246 + 38 * math.sin(a), a, 90, r, 4) for a in (-2.4, -1.2, -.2, .9, 2.2, 3.3))
    d = at(0, 0, snowfield(372, 5, "#cddae5", 9), sx=1.4)
    return p + d


asset("scenes/ice-field.png", 900, 480, ice_field(), "INTRO: the iceberg from the first game with a penguin-shaped hole; pan slowly", scale=1.5)


def flakes(seed):
    r = rng(seed)
    out = ""
    for _ in range(90):
        x, y, q, op = r.uniform(0, 640), r.uniform(0, 480), r.uniform(1, 3.6), round(r.uniform(.4, .95), 2)
        out += "".join(circ(x + dx, y + dy, q, "#fff", None, opacity=op) for dx in ((0,) if 5 < x < 635 else (-640, 0, 640)) for dy in ((0,) if 5 < y < 475 else (-480, 0, 480)))
    return out


asset("scenes/snowfall.png", 640, 480, flakes(3), "snowstorm; repeats every 640 x 480, move it diagonally", scale=1)
asset("scenes/hospital.png", 640, 480, bed(patient("closed")), "INTRO: asleep")
asset("scenes/hospital-awake.png", 640, 480, bed(patient("wide", (0, -2), "open")), "INTRO: wakes up")
asset("scenes/hospital-angry.png", 640, 480, bed(patient("angry")), "INTRO: remembers")


def room():
    """The penguin's igloo flat: desk, computer, window, posters."""
    p = rect(0, 0, 640, 480, lin("#dcecf4", "#a9c6d6"), None)
    for y in range(0, 372, 62):
        for x in range(-60 + (y // 62 % 2) * 55, 700, 110):
            p += path(rr(x, y, 106, 58, 7), lin("#f1f9fd", "#c6dce8"), "#93b2c2", 1.6)
    p += rect(0, 372, 640, 108, lin("#8a6242", "#5b3d24"), None) + "".join(line([(0, y), (640, y)], "#4b301a", 1.4) for y in (396, 424, 454)) + rect(0, 366, 640, 9, "#7fa1b2", None)
    p += rect(40, 60, 132, 116, lin("#4a86b8", "#cfe8f6"), None) + clip("M40 60H172V176H40Z", peak(90, 178, 60, 60, 2), peak(150, 180, 50, 42, 4)) + frame(32, 52, 148, 132, 10)
    p += shadow(rect(470, 52, 110, 140, lin("#f7f2e4", "#e0d5b8"), INK, 2), dx=1, dy=3, sd=2) + at(525, 126, cast.penguin(False, "calm", wings="out"), s=.62) + line([(482, 64), (568, 178)], "#e8352b", 6) + line([(568, 64), (482, 178)], "#e8352b", 6) + text(525, 184, "CAN'T FLY?", 14, "head", "#c2281f", "middle")
    # bed corner
    p += path(rr(-40, 320, 150, 74, 9), lin("#8ccbe8", "#3f8fbf"), INK, 2.6) + path(rr(-20, 300, 74, 34, 10), lin("#ffffff", "#cfdde5"), INK, 2.4)
    # desk
    p += rect(214, 306, 300, 16, lin("#d9a873", "#a3733f"), INK, 2.6) + rect(226, 322, 18, 108, lin("#a3733f", "#7a5230"), INK, 2.4) + rect(410, 322, 92, 108, lin("#b98452", "#7a5230"), INK, 2.4) + "".join(rect(418, 330 + i * 33, 76, 27, None, "#5b3d24", 1.6, 2) + circ(456, 343 + i * 33, 3, "#ffe07a", INK, 1) for i in range(3))
    p += rect(326, 290, 40, 16, "#8f979f", INK, 2.2) + path(rr(276, 186, 140, 106, 9), lin("#f0ece0", "#b9b19c"), INK, 2.8) + rect(288, 198, 116, 78, rad("#a9dcf5", "#2f6fa3", r=.8), INK, 2.2, 5) + circ(402, 284, 2.6, "#5dff74", None)
    p += rect(300, 298, 92, 9, lin("#f0ece0", "#b9b19c"), INK, 1.8, 2) + at(470, 306, path("M-8 0V-20H8V0Z", lin("#ff9384", "#c22a1c"), INK, 1.8) + path("M8 -16Q16 -15 15 -9T8 -5", None, INK, 2))
    return p + at(246, 306, path("M-15 0H15M0 0V-32L20 -58", None, INK, 6) + path("M0 0V-32L20 -58", None, "#c9ccd1", 2.6) + path("M8 -66L34 -52L20 -40Q4 -50 8 -66Z", lin("#ff9384", "#c22a1c"), INK, 2.2))


asset("scenes/room.png", 640, 480, room(), "the penguin's home; stand penguin-back-type at (346, 452)", layout={"screen": [288, 198, 116, 78], "chair": [346, 452]})


def browser(kind):
    p = rect(0, 0, 640, 480, "#2a2620", None) + path(rr(14, 12, 612, 456, 22), lin("#f0ece0", "#a9a18c"), INK, 4) + path(rr(42, 38, 556, 392, 14), "#f3f6f8", INK, 3.4)
    p += clip(rr(43, 39, 554, 390, 13), rect(42, 38, 556, 34, lin("#d6dde3", "#aab4bd"), None), *[circ(62 + i * 18, 55, 5.6, c, INK, 1) for i, c in enumerate(("#ff6a5a", "#ffce3a", "#5fd36a"))], path(rr(124, 45, 430, 20, 10), "#ffffff", "#8b96a0", 1.2), line([(42, 72), (598, 72)], INK, 1.6))
    if kind == "search":
        p += text(320, 176, "Pengle", 58, "head", "#2f86d8", "middle") + path(rr(110, 206, 420, 40, 20), "#ffffff", "#8b96a0", 2) + circ(505, 225, 7, None, "#5b6670", 2.6) + line([(510, 230), (516, 237)], "#5b6670", 3)
    else:
        p += rect(42, 74, 556, 44, lin("#2f6fa3", "#1f4f7a"), None) + text(60, 104, "FlightlessForum", 24, "head", "#fff") + path(rr(62, 132, 516, 118, 5), "#ffffff", "#b9c4cc", 1.4) + path(rr(74, 144, 62, 62, 4), "#cfe3ee", "#8b96a0", 1.2) + clip("M74 144H136V206H74Z", at(105, 226, cast.penguin(True), s=.72)) \
            + path(rr(62, 264, 516, 146, 5), "#ffffff", "#b9c4cc", 1.4) + path(rr(74, 276, 62, 62, 4), "#e3dccf", "#8b96a0", 1.2) + (clip("M74 276H136V338H74Z", at(105, 352, path("M-24 0C-26 -40 -14 -56 4 -56C20 -56 24 -44 22 -34L36 -28L20 -24C22 -10 22 0 22 0Z", lin("#c9ccd1", "#8d9096"), INK, 2) + circ(6, -42, 3, INK, None))))
    return p + path("M42 60Q320 34 598 60V38H42Z", "#fff", None, opacity=.12)


asset("scenes/screen-search.png", 640, 480, browser("search"), "computer screen with a search field; type into it letter by letter", layout={"address": slot(138, 45, 400, 20, "ui", 13, "#4b5660", "left", "middle"), "query": slot(132, 206, 350, 40, "ui", 21, INK, "left", "middle"), "results": slot(120, 262, 420, 150, "ui", 17, "#1f4f9a")})
asset("scenes/screen-forum.png", 640, 480, browser("forum"), "computer screen with a forum; two posts", layout={"address": slot(138, 45, 400, 20, "ui", 13, "#4b5660", "left", "middle"), "post_1": slot(150, 142, 416, 100, "ui", 18, INK), "name_1": slot(68, 210, 76, 18, "ui", 12, "#5b6670", "center", "middle"),
      "post_2": slot(150, 274, 416, 126, "ui", 18, INK), "name_2": slot(68, 342, 76, 18, "ui", 12, "#5b6670", "center", "middle")})


def newspaper():
    p = shadow(poly([(4, 2), (392, 0), (398, 298), (0, 300)], lin("#f7f3e8", "#d9d1bb"), "#6b634f", 1.6), dx=3, dy=6, sd=6)
    p += text(200, 40, "THE DAILY ICEBERG", 30, "black", INK, "middle") + line([(14, 50), (386, 50)], INK, 2) + line([(14, 54), (386, 54)], INK, .8) + text(200, 86, "PENGUIN HITS ICEBERG", 29, "head", INK, "middle") + text(200, 106, "Iceberg unharmed. \"Didn't feel a thing.\"", 15, "ui", "#4a4438", "middle")
    p += rect(18, 116, 176, 128, lin("#8d9aa3", "#d6dde1"), INK, 1.6) + clip("M18 116H194V244H18Z", path("M96 250C90 200 112 128 140 128C168 130 190 190 186 250Z", "#f2f4f5", "#5b6670", 2), path("M18 226Q100 214 194 228V246H18Z", "#ffffff", None), at(66, 166, cast.penguin(False, "closed", wings="out"), r=186, s=.72), path("M22 246Q34 214 66 212Q98 214 112 246Z", "#fff", "#8b96a0", 1))
    p += "".join(rect(206 + c * 92, 118 + i * 9.6, 84 if i % 7 != 6 else 48, 4, "#8b8474", None) for c in range(2) for i in range(18)) + "".join(rect(18, 252 + i * 9.6, 176 if i < 3 else 96, 4, "#8b8474", None) for i in range(4))
    return p


asset("scenes/newspaper.png", 412, 318, at(-200, -150, newspaper()), "INTRO: spins in at the whoosh and hit of frame 936", anchor=(203, 154))


def broken_glass():
    """Straight shards around the impact, joined by rings of cracks."""
    r = rng(8)
    cx, cy, n = 470, 140, 17
    spokes = []
    for i in range(n):
        a, q, points = 2 * math.pi * (i + r.uniform(-.3, .3)) / n, 0, []
        for step in (26, 62, 118, 200, 330, 620):
            a += r.uniform(-.05, .05)
            q = step * r.uniform(.88, 1.12)
            points.append((cx + q * math.cos(a), cy + q * math.sin(a)))
        spokes.append(points)
    p = ""
    for i in range(n):
        a, b = spokes[i], spokes[(i + 1) % n]
        for k in range(5):
            if r.random() < .42:
                p += poly([a[k], a[k + 1], b[k + 1], b[k]], r.choice(("#ffffff", "#ffffff", "#0b1a24")), None, opacity=round(r.uniform(.08, .3), 2))
        for k in range(1, 5):
            if r.random() < .72 - k * .08:
                p += line([a[k], b[k]], "#12222c", 2.2, opacity=.55) + line([a[k], b[k]], "#ffffff", 1.2)
        p += line(a, "#12222c", 3.4, opacity=.55) + line(a, "#ffffff", 1.7)
    return p + poly([q[0] for q in spokes], "#1b2a33", "#ffffff", 2)


asset("scenes/glass-break.png", 640, 480, broken_glass(), "INTRO: cracks over the picture at the glass break of frame 1137", scale=1.5)


def montage(kind):
    a, b, c = {"build": ("#ffb21f", "#f07a10", "#ffd76a"), "weld": ("#3a5fd0", "#1b2a7a", "#5f8bff"), "ready": ("#ff5a48", "#a81a10", "#ff8a7a")}[kind]
    p = rect(0, 0, 640, 480, lin(a, b), None) + "".join(poly([(320, 520), (320 + 900 * math.cos(math.radians(t)), 520 + 900 * math.sin(math.radians(t))), (320 + 900 * math.cos(math.radians(t + 6)), 520 + 900 * math.sin(math.radians(t + 6)))], c, None, opacity=.4) for t in range(180, 361, 12))
    p += poly([(-10, 400), (650, 372), (650, 490), (-10, 490)], INK, None, opacity=.25)
    if kind == "build":
        p += at(420, 398, rect(-130, -26, 260, 24, WOOD_PAINT, INK, 4, 3) + "".join(line([(x, -26), (x, -44)], INK, 6) + line([(x - 9, -45), (x + 9, -45)], INK, 6) for x in (-90, 0)) + line([(80, -26), (80, -60)], INK, 6) + line([(71, -61), (89, -61)], INK, 6), r=-3)
        p += at(230, 440, cast.penguin(True, "angry", (2, 0), "out", feet=True), s=3)
        p += at(388, 232, rect(-7, -6, 14, 140, lin("#d9a873", "#a3733f", a=0), INK, 4, 4) + rect(-46, -34, 92, 38, STEEL, INK, 4, 5), r=52) + poly(star(492, 300, 46, 20, 8, seed=2), "#fff6c4", INK, 3)
    elif kind == "weld":
        p += at(430, 420, path("M-100 0V-120L-60 -150H120V0Z", STEEL, INK, 4) + "".join(circ(x, y, 5, "#6d7077", INK, 1.6) for x in (-80, 0, 100) for y in (-20, -100)))
        p += at(210, 440, cast.penguin(True, "calm", (2, 0), "out", feet=True) + path("M-31 -90C-24 -102 24 -102 31 -90L29 -50Q0 -40 -29 -50Z", lin("#6d7077", "#2f3136"), INK, 2) + rect(-17, -78, 34, 14, "#1b3a2a", INK, 1.6, 2), s=3)
        p += circ(346, 296, 74, rad(("0", "#ffffff", 1), (".4", "#bfe6ff", .8), ("1", "#5fb4ff", 0), r=.5), None) + "".join(line([(346, 296), (346 + q * math.cos(t), 296 + q * math.sin(t))], "#fff6b8", 3) + circ(346 + q * math.cos(t), 296 + q * math.sin(t), 4, "#ffd24a", None) for t, q in ((.4, 120), (1.1, 100), (2.2, 90), (-.5, 130), (-1.4, 110), (3, 80), (1.7, 130)))
    else:
        p += at(430, 446, cast.dummy(), s=2.5) + at(190, 446, cast.penguin(True, "angry", (1, 0), "hips", feet=True), s=3.3)
    return p + "".join(rect(0, y, 640, 30, INK, None) for y in (0, 450))


for kind, use in (("build", "hammering the plank"), ("weld", "welding"), ("ready", "the penguin and the dummy, ready for revenge")):
    asset(f"scenes/montage-{kind}.png", 640, 480, montage(kind), f"INTRO, rock music montage: {use}")


def desk_top(lit):
    p = wood_grain(0, 0, 640, 480, 91, 66, ("#a8744a", "#855833"))
    p += path(rr(150, 92, 340, 262, 3), "#000", None, opacity=.16) + path(rr(144, 84, 340, 262, 3), lin("#fffdf4", "#ece2c8"), "#8b8066", 1.4)
    p += at(70, 90, circ(0, 0, 40, lin("#d8342a", "#8f1d14"), INK, 3) + circ(0, 0, 18, "#ffd76a" if lit else "#5b4a3a", INK, 2.4) + rect(-7, -84, 14, 46, "#8f979f", INK, 2.4)) + at(584, 380, circ(0, 0, 34, "#f7f2e4", INK, 2.6) + circ(0, 0, 26, "#5b3218", "#3a1f0e", 1.6) + path("M32 -10Q54 -8 50 10T30 14", None, INK, 3))
    if lit:
        return p + rect(0, 0, 640, 480, rad(("0", LAMP, .42), (".45", LAMP, .1), ("1", "#1a0f06", .46), box=(210, 150, 560)), None)
    return p + rect(0, 0, 640, 480, "#070b1c", None, opacity=.8)


asset("scenes/desk-dark.png", 640, 480, desk_top(False), "STORY INTRO: desk from above, lamp off")
asset("scenes/desk.png", 640, 480, desk_top(True), "STORY INTRO: lamp on at frame 22", layout={"paper": [144, 84, 340, 262]})


def notebook(c):
    return path(rr(-62, -80, 124, 160, 6), lin(*c), INK, 3) + path(rr(-44, -52, 88, 38, 4), "#fffdf4", INK, 2) + "".join(circ(-54, y, 3.4, "#f2f3f4", INK, 1.2) for y in range(-68, 80, 17))


asset("scenes/notebooks.png", 190, 214, at(-14, 6, notebook(("#4aa8f0", "#1f5fa3")), r=-14) + at(14, 0, notebook(("#ff7a5a", "#b8291c")) + text(0, -26, "PLANS", 18, "note", INK, "middle"), r=8), "STORY INTRO: dropped on the desk at frame 51", anchor=(95, 107), layout={"stage": [560, 170]})
asset("scenes/pencils.png", 200, 140, "".join(at(x, y, rect(-62, -6, 96, 12, lin(a, b), INK, 2.2) + poly([(34, -6), (56, 0), (34, 6)], "#f0d0a0", INK, 2) + poly([(49, -2), (56, 0), (49, 2)], INK, INK, 1) + rect(-74, -6, 14, 12, "#ff9ab0", INK, 2.2, 3), r=r) for x, y, r, a, b in ((0, -30, 12, "#ffe14a", "#d99a12"), (6, 4, -9, "#7be08a", "#2f9e3f"), (-4, 36, 5, "#8fd0ff", "#2f86d8"))),
      "STORY INTRO: grabbed at 118, slammed down at 158", anchor=(100, 70), layout={"stage": [320, 420]})
asset("scenes/books.png", 210, 190, "".join(at(dx, 70 - i * 32, path(rr(-84, -15, 168, 30, 4), lin(a, b), INK, 3) + rect(-76, -10, 6, 20, "#ffe07a", None) + rect(62, -10, 6, 20, "#ffe07a", None) + text(0, 5.4, s, 14.5, "head", "#fff", "middle")) for i, (dx, a, b, s) in enumerate(((0, "#b8291c", "#7a160e", "AERODYNAMICS"), (7, "#2f86d8", "#1b559c", "ROCKETRY FOR BIRDS"), (-6, "#3fae2e", "#1f6a16", "REVENGE, VOL. 2"), (5, "#8a4fd0", "#4f2490", "SNOW & SLEDS")))),
      "STORY INTRO: dropped at 202, 243 and 1042", anchor=(105, 100), layout={"stage": [90, 330]})


def plan(k):
    p = ""
    pen = dict(stroke="#2f5fa3", sw=2.6)
    if k >= 1:
        p += curve([(30, 60), (90, 58), (118, 80), (130, 130), (170, 168), (220, 170), (252, 150)], **pen) + line([(20, 236), (320, 234)], **pen) + text(40, 48, "ramp", 16, "note", "#2f5fa3")
    if k >= 2:
        p += at(76, 56, cast.dummy(), r=80, s=.32) + text(150, 60, "not me this time!", 16, "note", "#c2281f") + curve([(146, 58), (120, 50), (104, 44)], "#c2281f", 2)
    if k >= 3:
        p += curve([(254, 146), (280, 110), (306, 104), (326, 128)], "#c2281f", 2.4, stroke_dasharray="7 5") + text(190, 112, "whoosh", 15, "note", "#c2281f")
    if k >= 4:
        p += path("M270 234L282 176L296 158L312 180L322 234Z", "#dbe9f0", "#2f5fa3", 2.4) + line([(276, 170), (318, 226)], "#e8352b", 5) + line([(318, 170), (276, 226)], "#e8352b", 5) + text(210, 212, "BOOM", 24, "note", "#c2281f")
    return p


asset("scenes/plan.png", 340, 262, [plan(k) for k in range(5)], "STORY INTRO: the plan being drawn on the paper of scenes/desk.png", anchor=(0, 0), cols=3, layout={"stage": [144, 84]})


def ramp_top():
    p = rect(0, 0, 900, 480, lin((0, "#5a9fd8"), (.6, "#bfe0f4"), (1, "#eef7fc")), None) + g(peak(640, 420, 200, 170, 3) + peak(840, 420, 160, 120, 5), opacity=.75)
    p += at(740, 110, cloud(1), s=1.1) + at(300, 90, cloud(3), s=.9)
    edge = [(-20, 330), (200, 328), (420, 331), (540, 336), (610, 362), (650, 412), (664, 490)]
    d = smooth_d(edge, False) + "L-20 490Z"
    p += path(d, lin("#cfe6f0", "#9cc4d5"), None) + clip(d, *[poly([(x, 380), (x + 40, 372), (x + 12, 480), (x - 28, 480)], "#fff", None, opacity=.25) for x in range(0, 640, 90)])
    low = [(646, 490), (630, 420), (590, 384), (520, 366), (430, 372), (340, 362), (250, 374), (160, 360), (70, 373), (-20, 364)]
    p += rough(path(smooth_d(edge, False) + "L" + smooth_d(low, False)[1:] + "Z", lin("#ffffff", "#e6eef4"), "#a9bccb", 1.6), freq=.04, amount=.2, seed=3)
    return p + at(120, 330, rect(-4, -84, 8, 86, "#7b5a3a", INK, 2) + poly([(-46, -108), (40, -112), (58, -92), (42, -72), (-46, -74)], lin("#b98f5e", "#8d6840"), INK, 2.6) + text(-1, -84.5, "TEST FLIGHTS", 13, "note", "#2c1d10", "middle"))


asset("scenes/ramp-top.png", 900, 480, ramp_top(), "STORY INTRO, last shot: the penguin pushes the dummy to the edge at x = 540", scale=1.5, layout={"ground_y": 332})


def sea_sunset():
    p = rect(0, 0, 640, 480, lin((0, "#e88a4a"), (.6, "#ffd9a3"), (1, "#fff3df")), None) + blur(8, oval(330, 330, 330, 70, "#ffffff", None, opacity=.6))
    return p + rect(0, 380, 640, 100, lin("#3d86b5", "#1c4a70"), None)


def sea_front():
    d = smooth_d([(x, 404 + 5 * math.sin(x / 38)) for x in range(-20, 680, 20)], False)
    p = path(d + "L680 490H-20Z", lin((0, "#4f9ac6"), (1, "#1c4a70")), None) + path(d, None, "#cfeaf7", 2, opacity=.7)
    p += "".join(path(f"M{x} {y}q9 -6 18 0t18 0", None, "#cfeaf7", 1.6, opacity=.6) for x, y in ((40, 424), (180, 440), (470, 430), (560, 452), (320, 460)))
    return p


asset("scenes/sea-sunset.png", 640, 480, sea_sunset(), "STORY OUTRO: sea at sunset; the wall sinks between this and scenes/sea-front.png")
asset("scenes/sea-front.png", 640, 480, sea_front(), "STORY OUTRO: the water in front of the sinking wall")


def world():
    p = rect(0, 0, 640, 480, "#0b2233", None) + "".join(line([(x, 0), (x, 480)], "#1d5a78", 1, opacity=.5) for x in range(0, 640, 32)) + "".join(line([(0, y), (640, y)], "#1d5a78", 1, opacity=.5) for y in range(0, 480, 32))
    lands = ([(60, 110), (130, 84), (210, 96), (236, 130), (200, 160), (184, 196), (150, 214), (118, 176), (76, 150)], [(180, 226), (230, 236), (250, 276), (222, 330), (200, 366), (186, 320), (170, 268)], [(300, 110), (350, 88), (400, 104), (392, 140), (346, 152), (312, 146)],
             [(310, 178), (372, 172), (404, 214), (386, 262), (356, 318), (330, 278), (304, 224)], [(410, 96), (500, 72), (590, 100), (580, 156), (520, 196), (470, 206), (430, 160)], [(500, 276), (560, 266), (590, 300), (556, 330), (506, 314)], [(60, 420), (200, 404), (340, 414), (480, 402), (590, 420), (560, 452), (90, 454)])
    p += "".join(blob(q, "#1f7a6a", "#5fffd0", 1.6, tension=.35) for q in lands)
    r = rng(6)
    spots = []
    while len(spots) < 34:
        x, y = r.uniform(30, 610), r.choice((r.uniform(62, 92), r.uniform(330, 400), r.uniform(62, 440)))
        if any(math.hypot(x - a, y - b) < 26 for a, b in spots):
            continue
        spots.append((x, y))
        p += at(x, y, circ(0, 0, 11, None, "#ff4a3a", 1.4, opacity=.7) + poly([(-6, 5), (-2, -6), (2, -2), (4, -7), (7, 5)], "#ffffff", "#ff4a3a", 1.2))
    return p + rect(0, 0, 640, 44, "#081a27", None) + line([(0, 44), (640, 44)], "#5fffd0", 1.4) + text(20, 32, "KNOWN ICEBERGS", 25, "head", "#ff6a5a") + text(576, 33, "143,219", 24, "lcd", "#ff6a5a", "end")


asset("scenes/world-map.png", 640, 480, world(), "STORY OUTRO, dramatic hit of frame 931: there are more of them")


def cellar(open_):
    p = rect(0, 0, 640, 480, lin("#2c3a46", "#141c24"), None)
    for y in range(0, 372, 46):
        for x in range(-50 + (y // 46 % 2) * 42, 700, 84):
            p += path(rr(x, y, 80, 42, 5), lin("#4c6172", "#34444f"), "#1b252d", 1.8)
    p += rect(0, 372, 640, 108, lin("#3a332c", "#1c1814"), INK, 2) + line([(300, 0), (300, 66)], INK, 3) + path("M274 92Q278 62 300 62T326 92Z", lin("#c2281f", "#7a160e"), INK, 2.4)
    p += poly([(280, 92), (320, 92), (470, 430), (130, 430)], lin(("0", LAMP, .4), ("1", LAMP, 0)), None) + oval(300, 418, 170, 20, LAMP, None, opacity=.14)
    p += at(560, 372, path("M-46 0V-190H46V0Z", lin("#6b4a30", "#432c1a"), INK, 3) + "".join(line([(x, -188), (x, -2)], "#2c1a0c", 1.6) for x in (-20, 6, 28)) + circ(-34, -92, 5, "#ffe07a", INK, 1.6)) + at(70, 372, rect(-50, -110, 100, 10, WOOD_PAINT, INK, 2.2) + rect(-50, -50, 100, 10, WOOD_PAINT, INK, 2.2) + "".join(rect(x, -110, 8, 110, WOOD_PAINT, INK, 2) for x in (-50, 42)) + rect(-34, -138, 24, 28, "#5f8bff", INK, 2, 3) + rect(0, -130, 30, 20, "#ff8a1c", INK, 2, 3) + circ(10, -64, 13, "#8d9096", INK, 2.2))
    return p


asset("scenes/cellar.png", 640, 480, cellar(0), "STORY OUTRO: the cellar behind the creaking door of frame 1176; the chest stands at (300, 424)", layout={"chest": [300, 424]})


def cloth(t):
    """Sheet over the chest, pulled away to the left."""
    x = -210 * t
    top = 126 * (1 - t * .75)
    p = [(-92 + x * .9, 6), (-96 + x, -top * .5), (-70 + x, -top * .96), (0 + x * .6, -top), (66 + x * .5, -top * .94), (92 + x * .5, -top * .5), (98 + x * .4, 6)]
    d = smooth_d(p, False, .45) + f"Q{74 + x * .4:.0f} -6 {52 + x * .5:.0f} 6T{6 + x * .6:.0f} 6T{-40 + x * .8:.0f} 6T{-92 + x * .9:.0f} 6Z"
    return path(d, lin("#e6e2d6", "#a39c88"), INK, 2.8) + "".join(curve([(q + x * .7, -top * .84), (q * 1.12 + x * .75, -top * .4), (q * 1.06 + x * .7, 0)], "#857d68", 1.8) for q in (-54, -18, 22, 60))


asset("scenes/cloth.png", 460, 160, [cloth(t) for t in (0, .3, .65, 1)], "STORY OUTRO: pulled off the chest at frame 1292", anchor=(330, 138), cols=1)
asset("scenes/light-beam.png", 420, 400, poly([(-66, 0), (66, 0), (200, -390), (-200, -390)], lin(("0", "#fff3a8", 0), ("1", "#fff3a8", .85)), None) + poly([(-30, 0), (30, 0), (90, -390), (-90, -390)], lin(("0", "#ffffff", 0), ("1", "#ffffff", .8)), None), "STORY OUTRO: out of the open chest, frame 1387; its base is the chest's rim", anchor=(210, 394), scale=1.5, layout={"stage": [300, 362]})
asset("scenes/rod.png", 40, 190, rect(-5, -80, 10, 160, lin("#5dff74", "#d8ffde", "#1f9e35", a=0), INK, 2.6, 4) + rect(-9, -86, 18, 16, STEEL, INK, 2.2, 3) + rect(-9, 70, 18, 16, STEEL, INK, 2.2, 3), "STORY OUTRO: the glowing rod he grabs at frame 1365", anchor=(20, 95), scale=3)


def stars(seed, w, h, count=70):
    r = rng(seed)
    return "".join(circ(r.uniform(0, w), r.uniform(0, h), r.uniform(.8, 2), "#fff", None, opacity=round(r.uniform(.4, 1), 2)) for _ in range(count))


def outside(state):
    p = rect(0, 0, 900, 480, lin((0, "#1b2c5a"), (.6, "#6f8fc4"), (1, "#dfeaf6")), None)
    p += stars(12, 900, 220) + circ(760, 86, 34, rad("#fffbe6", "#f0e2ac"), None)
    p += g(peak(560, 380, 190, 140, 3) + peak(820, 380, 150, 100, 7), opacity=.7) + at(0, 0, snowfield(374, 15, "#b9cbdc", 6), sx=1.42)
    dome = "M34 392C34 230 120 170 220 170S406 230 406 392Z"
    p += path(dome, lin("#ffffff", "#a9c6da"), INK, 3.4) + clip(dome, *[curve([(20, y), (220, y - 14), (420, y)], "#86a7bd", 2) for y in (240, 290, 340)], *[line([(x, y), (x + 4, y + 48)], "#86a7bd", 2) for y, xs in ((192, (150, 220, 290)), (236, (100, 180, 330)), (286, (70, 340, 380)), (336, (56, 130, 372))) for x in xs])
    p += path("M246 396V318C246 280 270 262 304 262S362 280 362 318V396Z", "#8fb0c4", INK, 3) + path("M262 396V320C262 294 280 280 304 280S346 294 346 320V396Z", "#1b2430" if state else lin("#8a5a34", "#55341b"), INK, 2.8)
    if not state:
        p += "".join(line([(x, 286 + abs(x - 304) * .3), (x, 394)], "#3c2614", 1.8) for x in (283, 304, 325)) + circ(336, 344, 4, "#ffe07a", INK, 1.6)
    else:
        p += poly([(262, 396), (262, 330), (278, 344), (270, 366), (282, 380), (274, 396)], "#7a5232", INK, 2) + poly([(346, 396), (346, 316), (332, 330), (340, 352), (330, 372), (338, 396)], "#7a5232", INK, 2)
    return p + at(442, 392, rect(-4, -56, 8, 58, "#7b5a3a", INK, 2) + path("M-22 -78H14Q24 -78 24 -66V-52H-22Z", lin("#ff7a5a", "#b8291c"), INK, 2.4) + rect(16, -92, 4, 18, "#ffe14a", INK, 1.2))


asset("scenes/home.png", 900, 480, outside(False), "STORY and CLASSIC OUTRO: home at night, door shut", scale=1.5, layout={"door": [304, 396], "ground_y": 398})
asset("scenes/home-door-open.png", 900, 480, outside(True), "STORY OUTRO: after the door bursts at frame 1679; the penguin pushes the chest out to the right", scale=1.5, layout={"door": [304, 396], "ground_y": 398})
asset("scenes/splinters.png", 250, 210, "".join(at(100 * math.cos(a) * q, -40 + 80 * math.sin(a) * q, poly([(-16, -4), (12, -6), (18, 2), (-10, 6)], lin("#a56f42", "#67401f"), INK, 1.8), r=math.degrees(a) * 1.7) for a, q in ((-2.8, .7), (-2.1, .9), (-1.5, .6), (-1, .95), (-.4, .75), (.2, .9), (2.6, .5), (.8, .5))) + blur(5, oval(0, 10, 70, 22, "#fff", None, opacity=.6)), "door in pieces; scale up from 40% while fading", anchor=(125, 150))


def sunset():
    p = rect(0, 0, 640, 480, lin((0, "#2f5fc0"), (.4, "#f59a6a"), (.62, "#ffe09a"), (.63, "#e8a05a"), (.8, "#8a4f7a"), (1, "#3a2a5a")), None)
    p += circ(330, 282, 58, rad("#fffbe0", "#ffe07a"), None) + rect(0, 300, 640, 180, lin((0, "#f0a65f"), (.3, "#a35f86"), (1, "#2f2656")), None)
    r = rng(4)
    p += "".join(rect(330 - w / 2 + r.uniform(-16, 16), 306 + i * 11, w, 3.4, "#fff0b0", None, r=1.7, opacity=round(.85 - i * .05, 2)) for i, w in enumerate((110, 96, 104, 80, 90, 66, 74, 50, 58, 40, 44, 28, 30, 18)))
    return p + g(at(110, 130, cloud(0), s=1.05) + at(540, 100, cloud(2), s=.9) + at(480, 226, cloud(1), s=.5), opacity=.72)


asset("scenes/sunset.png", 640, 480, sunset(), "CLASSIC OUTRO, frames 2-412: over the sea, birds from 315; penguin-glide drifts from left to right")
asset("scenes/seagulls.png", 60, 26, [path(d, None, INK, 4) + path(d, None, "#ffffff", 1.8) for d in ("M-24 -8Q-12 -12 0 2Q12 -12 24 -8", "M-24 4Q-12 -4 0 0Q12 -4 24 4")], "CLASSIC OUTRO: birds", anchor=(30, 13), scale=3)


def crowd():
    p = rect(0, 0, 640, 480, lin((0, "#1b2c5a"), (.6, "#6f8fc4"), (1, "#dfeaf6")), None) + stars(12, 640, 200) + g(peak(120, 330, 160, 120, 3) + peak(520, 330, 170, 130, 8), opacity=.7) + snowfield(328, 5, "#b9cbdc", 6)
    p += at(320, 120, path("M-216 -34H216V30H-216Z", lin("#ffffff", "#dbe6ee"), INK, 3) + text(0, 14, "HE CAN FLY!", 40, "head", "#e8352b", "middle", stroke=INK, sw=4)) + "".join(line([(x, 150), (x * .9 + 32, 330)], INK, 5) + line([(x, 150), (x * .9 + 32, 330)], "#b98f5e", 2.6) for x in (110, 530))
    r = rng(7)
    for row, (y, s, k) in enumerate(((372, .86, 9), (424, 1.08, 8), (492, 1.36, 6))):
        for i in range(k):
            x = 640 * (i + .5) / k + r.uniform(-14, 14)
            who = cast.penguin(False, r.choice(("calm", "wide", "calm")), (0, -1), r.choice(("up", "up", "down", "out")), r.choice(("open", "open", "shut")), feet=False)
            p += at(x, y + r.uniform(-7, 7), who, s=s)
            if (i + row) % 3 == 1:
                p += at(x + 16 * s, y - 34 * s, rect(-13, -9, 26, 18, "#2b2d31", INK, 2, 3) + circ(0, 0, 6, "#8fb0c4", INK, 1.6) + rect(5, -13, 7, 4, "#c9ccd1", INK, 1), s=s)
    return p


asset("scenes/crowd.png", 640, 480, crowd(), "CLASSIC OUTRO: who rang the doorbell; add scenes/camera-flash.png in the bullet time of frames 842-850")
asset("scenes/camera-flash.png", 90, 90, poly(star(0, 0, 42, 7, 4), "#ffffff", None) + poly(star(0, 0, 26, 7, 4, a0=-45), "#ffffff", None) + circ(0, 0, 22, rad(("0", "#ffffff", 1), ("1", "#dff1ff", 0), r=.5), None), "flash of a camera, two ticks each", anchor=(45, 45))


def stratosphere():
    p = rect(0, 0, 640, 480, lin((0, "#050817"), (.45, "#0f2c66"), (.75, "#4f9be0"), (.86, "#d8effb")), None)
    r = rng(2)
    p += "".join(circ(r.uniform(0, 640), r.uniform(0, 250) ** 1, r.uniform(.6, 1.8), "#fff", None, opacity=round(r.uniform(.4, 1), 2)) for _ in range(110))
    d = "M-60 480Q320 330 700 480V500H-60Z"
    return p + blur(9, path("M-60 474Q320 318 700 474", None, "#bfe8ff", 16, opacity=.8)) + path(d, lin((0, "#3f8fd0"), (1, "#1b4f8f")), None) + clip(d, *[blob(q, "#4f9a5a", None, tension=.4, opacity=.9) for q in ([(150, 436), (240, 408), (300, 420), (270, 452), (190, 470)], [(380, 412), (470, 424), (520, 452), (440, 462), (396, 440)])], *[blur(2, oval(x, y, w, 5, "#fff", None, opacity=.75)) for x, y, w in ((120, 460, 60), (330, 404, 70), (500, 440, 50), (400, 470, 80))])


asset("scenes/stratosphere.png", 640, 480, stratosphere(), "PACIFIST: the dummy above the clouds, whoosh at 1, 234 and the fly-by at 444")
asset("scenes/dummy-reentry.png", 260, 120, [blob([(66, -6), (46, -40), (-10, -48 + 5 * f), (-90, -26), (-180, -30 * f), (-96, 6), (-150, 34 * f), (-20, 46 - 4 * f), (46, 34)], lin(("0", "#ff5a10", 0), (".5", "#ff8a1c", .85), ("1", "#ffe98a", 1), a=0), None) + at(-30, 2, cast.dummy(), r=84, s=1) for f in (1, -1)], "PACIFIST: coming down like a warhead; nose to the right, turn as needed", anchor=(184, 60), cols=1)


def title_card():
    r = rng(31)
    p = rect(0, 0, 640, 480, "#f2b51d", None) + "".join(circ(x + (y // 14 % 2) * 7, y, 1 + 4.2 * (y / 480), "#e08a10", None) for y in range(0, 490, 14) for x in range(0, 650, 14))
    splat = ring(400, 250, 250, 190, 34, .3, 12)
    p += poly(splat, INK, None) + "".join(circ(r.uniform(130, 640), r.uniform(20, 470), r.uniform(3, 11), INK, None) for _ in range(30))
    p += at(146, 452, at(0, 0, cast.dummy(), r=-6, s=3.1))
    p += at(436, 196, text(0, 0, "THE DUMMY", 74, "head", "#ffffff", "middle", stroke="#e8352b", sw=9) + text(0, 0, "THE DUMMY", 74, "head", "#ffffff", "middle"), r=-5)
    p += at(438, 250, rect(-176, -20, 352, 38, "#ffe14a", INK, 3) + text(0, 9, "INTER-CONTINENTAL BALLISTIC PENGUIN", 22, "head", INK, "middle"), r=-5)
    return p + at(446, 308, text(0, 0, "Never hurt a snowman in his life", 25, "note", "#ffffff", "middle"), r=-5)


asset("scenes/title-card.png", 640, 480, title_card(), "PACIFIST, frame 808: freeze-frame introduction of the dummy")


def town(state):
    night = state == "nuke"
    p = rect(0, 0, 640, 480, lin((0, "#5aa5e0"), (.7, "#d8effb"), (1, "#ffffff")) if not night else lin((0, "#5b1408"), (.5, "#e8641a"), (.8, "#ffd76a"), (1, "#fff3c4")), None)
    p += g(peak(110, 350, 150, 100, 3) + peak(560, 350, 150, 118, 8), opacity=.7) + snowfield(350, 5, "#cddae5" if not night else "#e8b98a", 6)

    def house(x, y, s, wall, roof, broken=False):
        q = rect(-60, -80, 120, 80, lin(*wall), INK, 3) + poly([(-76, -78), (0, -134), (76, -78)], lin(*roof), INK, 3) + path("M-70 -84L0 -136L70 -84Q40 -96 20 -110Q0 -118 -22 -106Q-44 -90 -70 -84Z", "#ffffff", "#a9bccb", 1.4)
        q += rect(-14, -44, 28, 44, lin("#8a5a34", "#55341b"), INK, 2.4) + circ(8, -22, 2.4, "#ffe07a", None) + "".join(rect(wx, -62, 24, 24, lin("#ffe9a8", "#ffc84a"), INK, 2.2) + line([(wx + 12, -62), (wx + 12, -38)], INK, 1.6) + line([(wx, -50), (wx + 24, -50)], INK, 1.6) for wx in (-48, 24))
        if broken:
            hole = [(-34, -104), (-22, -112), (-14, -100), (-2, -108), (8, -98), (18, -108), (30, -100), (40, -104), (34, -88), (22, -82), (6, -86), (-8, -80), (-24, -88)]
            q += poly(hole, "#2a1f18", INK, 2.2) + clip("M-90 -240H90V-92L34 -88L22 -84L6 -88L-8 -83L-24 -90L-90 -92Z", at(4, -150, cast.dummy(), r=188, s=.78))
            q += "".join(at(x, y, poly([(-9, -3), (8, -4), (11, 2), (-7, 4)], lin(*roof), INK, 1.6), r=a) for x, y, a in ((-52, -140, 30), (-40, -166, -50), (56, -146, 70), (46, -174, 15), (70, -118, -20)))
            q += "".join(line([(x, -80), (x + d, -62), (x - d, -48)], INK, 1.8) for x, d in ((-12, 5), (12, -6)))
        return at(x, y, q, s=s)

    if state != "nuke":
        p += house(118, 394, .8, ("#ffd9a8", "#d9a05f"), ("#c2281f", "#7a160e")) + house(532, 398, .85, ("#cfe3ee", "#8fb0c4"), ("#2f6fa3", "#1b3f70")) + house(322, 440, 1.5, ("#fff0d0", "#e0bd84"), ("#3fae2e", "#1f6a16"), state == "crash")
        p += at(436, 446, rect(-3, -44, 6, 46, "#7b5a3a", INK, 1.8) + rect(-38, -64, 76, 26, lin("#ffffff", "#dbe6ee"), INK, 2.2, 3) + text(0, -46, "ICEBERG INC.", 13, "head", "#2f86d8", "middle"))
    return p


asset("scenes/town.png", 640, 480, town("calm"), "PACIFIST: somebody's house, whoosh and crash from frame 954")
asset("scenes/town-crash.png", 640, 480, town("crash"), "PACIFIST, `nonuke` from 1107: the dummy in the roof")
asset("scenes/town-nuke.png", 640, 480, town("nuke"), "PACIFIST, `nuke` from 1281: backdrop of the mushroom cloud, flash p3 first")


def mushroom(t):
    r = rng(17)
    h, w = 60 + 224 * t, 40 + 120 * t
    p = blur(5, oval(0, 0, 70 + 140 * t, 14 + 6 * t, "#ffe3b0", None, opacity=.85))
    tones = (("#7a2410", 7), ("#d9500f", 0), ("#ffb52a", -9), ("#fff0b0", -18))
    for c, off in tones:
        q = "".join(circ(r.uniform(-.34, .34) * w * .8, -h * u * .9, max(2, w * .25 + off * .5), c, None) for u in (0, .14, .28, .42, .56, .7, .84))
        q += "".join(circ(w * .72 * math.cos(a), -h + w * .34 * math.sin(a), max(3, w * .42 + off), c, None) for a in [i * math.pi / 5 for i in range(10)])
        q += oval(0, -h, w * .7, max(2, w * .3 + off), c, None)
        q += "".join(circ(x * (80 + 130 * t), -4 - k * (1 - abs(x)) * 14, max(2, (9 + 14 * t) * (1.5 - abs(x)) * k + off * .5), c, None) for x, k in ((-1, .8), (-.84, 1.2), (-.66, .9), (-.5, 1.3), (-.3, 1), (.3, 1.2), (.48, .9), (.62, 1.3), (.82, 1), (1, .9))) if c != "#fff0b0" else ""
        p += q
    return p + oval(0, -h * .55, w * .62, 8 + 9 * t, None, "#ffe9b8", 5, opacity=round(.8 - .4 * t, 2))


asset("scenes/mushroom-cloud.png", 480, 440, [mushroom(t) for t in (.12, .35, .6, .82, 1)], "PACIFIST with the Nuclear Warhead: play once from frame 1295", anchor=(240, 412), cols=3, scale=1, layout={"stage": [320, 420]})


def finale():
    p = rect(0, 0, 640, 480, lin((0, "#f59a6a"), (.6, "#ffe6bd"), (1, "#fff8ea")), None) + g(peak(100, 350, 150, 90, 3) + peak(560, 350, 150, 110, 8), opacity=.6) + snowfield(340, 5, "#e0d3cc", 6)
    p += oval(320, 414, 230, 40, lin("#6b5a50", "#3b302a"), INK, 3) + oval(320, 420, 196, 28, lin("#40342d", "#241c18"), None)
    p += at(320, 432, cast.dummy(), s=1.7)
    return p + at(320, 236, poly([(-4, 26), (4, 26), (4, 60), (-4, 60)], "#b98f5e", INK, 2) + circ(0, -8, 36, "#fff", INK, 3) + circ(0, -8, 29, None, "#3fae2e", 6) + path("M0 -37V21M0 -8L-20 12M0 -8L20 12", None, "#3fae2e", 6))


asset("scenes/pacifist-finale.png", 640, 480, finale(), "PACIFIST, `finale`: peace at last; the I.C.B.P. medal follows at frame 1559")

asset("scenes/caption.png", 640, 62, rect(0, 0, 640, 62, "#0b0d10", None, opacity=.82) + line([(0, 1), (640, 1)], "#ffffff", 1, opacity=.35), "bar for the captions of a cutscene", layout={"stage": [0, 418], "text": slot(40, 4, 560, 54, "type", 17, "#ffffff", "center", "middle")})
asset("scenes/skip.png", 110, 24, path(rr(0, 0, 104, 20, 10), "#0b0d10", "#ffffff", 1, opacity=.62) + text(44, 14.6, "click to skip", 13, "ui", "#ffffff", "middle") + poly([(82, 6), (82, 14), (88, 10)], "#fff", None) + poly([(89, 6), (89, 14), (95, 10)], "#fff", None), "shown when the mouse moves", anchor=(3, 2), layout={"stage": [528, 8]})

# --- Planet Crusher ----------------------------------------------------------------------------
LANDS = ([(-86, -72), (-40, -98), (4, -84), (-6, -54), (-30, -38), (-34, -8), (-62, -20), (-96, -36)], [(-36, 4), (-4, 12), (8, 44), (-14, 84), (-28, 60), (-44, 30)], [(30, -92), (72, -84), (104, -44), (110, 0), (78, 10), (60, -20), (34, -34), (26, -62)], [(44, 24), (78, 30), (84, 62), (56, 80), (36, 56)])


def disc_d(r):
    return f"M{-r} 0A{r} {r} 0 0 1 {r} 0A{r} {r} 0 0 1 {-r} 0Z"


def planet(cracks=0.):
    r0 = 125
    p = blur(8, circ(0, 0, r0 + 6, "#7cc8ff", None, opacity=.55)) + circ(0, 0, r0, rad("#6cc4f4", "#2f86c8", "#0f3f78", at=(.36, .3), r=.85), INK, 3)
    p += clip(disc_d(r0), *[blob(q, lin("#7cc45a", "#3f7f3a"), "#2a5a2a", 1.4, tension=.4) for q in LANDS], blob([(-70, 108), (0, 96), (70, 106), (60, 130), (-60, 130)], "#ffffff", None), blob([(-60, -112), (0, -106), (54, -114), (40, -130), (-40, -130)], "#ffffff", None),
              *[blur(2, oval(x, y, w, 6, "#fff", None, opacity=.6)) for x, y, w in ((-60, 10, 44), (40, -50, 50), (10, 70, 40), (80, 40, 30), (-20, -70, 40))], circ(34, 34, 150, None, "#04122a", 60, opacity=.38))
    if cracks:
        glow, core = "", ""
        for i, a in enumerate((0, .7, 1.5, 2.3, 3.1, 3.9, 4.7, 5.5)):
            q, ang, pts_ = rng(40 + i), a, [(0, -104)]
            for _ in range(9):
                ang += q.uniform(-.5, .5)
                pts_.append((pts_[-1][0] + 26 * math.sin(ang) * .9, pts_[-1][1] + 26 * math.cos(ang) * (1 if math.cos(a) > -.3 else .4)))
            k = max(2, int(len(pts_) * min(1, cracks)))
            if i / 8 < cracks + .2:
                glow += line(pts_[:k], "#ff6a10", 9 * cracks + 2, opacity=.75)
                core += line(pts_[:k], "#fff0a0", 3.4 * cracks + .8)
        p += clip(disc_d(r0), glow, core)
    return p


asset("scenes/space.png", 640, 480, rect(0, 0, 640, 480, rad("#1b2050", "#05060f", r=.8), None) + blur(30, oval(150, 120, 170, 60, "#6a3fb0", None, opacity=.35), oval(520, 380, 180, 70, "#2f6fb0", None, opacity=.35))
      + "".join(circ(q.uniform(0, 640), q.uniform(0, 480), q.uniform(.5, 2), "#fff", None, opacity=round(q.uniform(.35, 1), 2)) for q in [rng(9)] for _ in range(170)), "PLANET CRUSHER backdrop", scale=1.5)
asset("scenes/planet.png", 320, 320, [planet(c) for c in (0, .2, .4, .6, .8, 1)], "PLANET CRUSHER: cracks spread from the impact at (0, -125); frame = 1 + cracks frame / 164 * 5", anchor=(160, 160), cols=3, scale=1.5, layout={"stage": [320, 250]})
SPLIT = [(6, -130), (-10, -96), (12, -64), (-14, -30), (10, 4), (-8, 40), (14, 76), (-6, 130)]
for side, s in (("left", -1), ("right", 1)):
    half = poly_d(SPLIT + [(SPLIT[-1][0], 160), (s * 160, 160), (s * 160, -160), (SPLIT[0][0], -160)])
    asset(f"scenes/planet-{side}.png", 320, 320, clip(half, planet(1), clip(disc_d(125), line(SPLIT, "#ff6a10", 16), line(SPLIT, "#fff0a0", 7))),
          f"PLANET CRUSHER: {side} half, drifts apart with effects/planet-particle.png in between", anchor=(160, 160), scale=1.5)
asset("scenes/impact-ring.png", 300, 90, [oval(0, 0, 20 + 118 * t, 6 + 30 * t, None, "#fff3c4", 7 * (1 - t) + 1.5, opacity=round(1 - t * .85, 2)) for t in (0, .33, .66, 1)], "PLANET CRUSHER: ring where the dummy hits", anchor=(150, 45), cols=2)

# --- secrets in the flight ---------------------------------------------------------------------


def rob(state):
    p = path("M0 -92V-104", None, INK, 5) + path("M0 -92V-104", None, "#c9ccd1", 2.4) + circ(0, -108, 5.4, "#ff4a3a" if state else "#8f1d14", INK, 2)
    p += path(rr(-40, -92, 80, 62, 12), lin("#e6e9ec", "#8f979f"), INK, 3) + path(rr(-31, -80, 62, 27, 8), "#14181c", INK, 2)
    p += "".join(circ(x, -66.5, 7.4, rad("#ffffff", "#5ce1ff", "#1b7fa3"), None) for x in (-15, 15))
    p += path(rr(-20, -46, 40, 9 if state else 6, 2), "#14181c", INK, 1.6) + "".join(rect(-17 + i * 7, -44.5, 5, 6 if state else 3, "#8dff9a", None) for i in range(5))
    p += rect(-48, -74, 8, 24, "#7c838a", INK, 2.2, 3) + rect(40, -74, 8, 24, "#7c838a", INK, 2.2, 3) + rect(-11, -30, 22, 9, "#7c838a", INK, 2)
    return p + path("M-50 8V-10Q-48 -22 -34 -22H34Q48 -22 50 -10V8Z", lin("#ff7a5a", "#b8291c"), INK, 3) + text(0, 0, "ROB", 14, "head", "#fff", "middle", stroke=INK, sw=2.4)


asset("secrets/rob.png", 116, 126, [rob(0), rob(1)], "face of the robot; frames silent, talking", anchor=(58, 118), scale=3)
asset("secrets/rob-panel.png", 330, 116, path(rr(0, 0, 316, 100, 8), lin("#3b3f45", "#17191c"), INK, 3) + path(rr(8, 8, 84, 84, 5), lin("#123a2a", "#07150f"), "#8dff9a", 1.6) + "".join(line([(9, y), (91, y)], "#8dff9a", .6, opacity=.25) for y in range(12, 92, 5)) + path(rr(100, 8, 208, 84, 5), "#050a07", "#5b6067", 1.6) + text(108, 22, "INCOMING TRANSMISSION", 11, "ui", "#5fae76"),
      "`rob64_com`: message before the supply box", anchor=(5, 5), layout={"stage": [160, 60], "face": {"at": [50, 88], "scale": .72}, "text": slot(108, 28, 194, 60, "type", 14, "#8dff9a", "left", "top")})
asset("secrets/rise.png", 640, 480, rect(0, 0, 640, 480, lin(("0", "#1b1030", .85), ("1", "#1b1030", .55)), None) + blur(10, poly([(270, 0), (370, 0), (460, 480), (180, 480)], lin(("0", "#fff6c4", .85), ("1", "#fff6c4", .25)), None)) + blur(3, *[poly([(300 + i * 14, 0), (306 + i * 14, 0), (240 + i * 60, 480), (226 + i * 60, 480)], "#fff", None, opacity=.2) for i in range(4)]),
      "`riseFromYourGrave`: light from above; type the words over it", scale=1, layout={"text": slot(70, 130, 500, 170, "black", 30, "#fff6c4", "center", "middle", outline=INK)})

# --- storyboards -------------------------------------------------------------------------------


def shot(frame_, background, caption="", *actors, **kw):
    return {"frame": frame_, "background": background, "caption": caption, "actors": list(actors)} | kw


def actor(art, at_, to=None, **kw):
    return {"art": f"{art}.png", "at": list(at_)} | ({"to": list(to)} if to else {}) | kw


ROOM_SEAT = (346, 452)
SCENES["intro"] = {"end": 1488, "shots": [
    shot(1, "scenes/ice-field.png", "", actor("scenes/penguin-stuck", (300, 410), fps=3), actor("scenes/snowfall", (0, 0), drift=[-5, 6]), pan=[[0, 0], [-240, 0]]),
    shot(150, "scenes/ice-field.png", "Learning to fly did not go as planned.", actor("scenes/penguin-stuck", (150, 410), fps=3), actor("scenes/snowfall", (0, 0), drift=[-5, 6]), pan=[[-240, 0], [-260, 0]]),
    shot(240, "scenes/hospital.png", "Three weeks later..."),
    shot(287, "scenes/hospital-awake.png", ""),
    shot(400, "scenes/hospital-angry.png", "He remembered everything. The ramp. The wind. The iceberg."),
    shot(524, "scenes/room.png", "Back home.", actor("scenes/penguin-walk", (-60, 440), (300, 440), until=583)),
    shot(583, "scenes/room.png", "", actor("scenes/penguin-back-type", ROOM_SEAT, fps=10)),
    shot(629, "scenes/screen-search.png", "", type={"slot": "query", "text": "penguins flying"}),
    shot(742, "scenes/screen-search.png", "", type={"slot": "results", "text": "Did you mean: penguins falling?\n0 birds found that have ever...\n\"Penguins can't fly\" (4,190,000 results)"}),
    shot(936, "scenes/room.png", "", actor("scenes/newspaper", (320, 220), spin=720, scale=[0.1, 1], until=950)),
    shot(1022, "scenes/room.png", "", actor("scenes/penguin-closeup", (320, 266), index=2)),
    shot(1075, "scenes/montage-build.png", ""),
    shot(1137, "scenes/room.png", "", actor("scenes/penguin-closeup", (320, 266), index=2), actor("scenes/glass-break", (0, 0))),
    shot(1200, "scenes/montage-weld.png", ""),
    shot(1300, "scenes/montage-ready.png", "This time somebody else goes first."),
]}
SCENES["story_intro"] = {"end": 1247, "shots": [
    shot(1, "scenes/desk-dark.png"), shot(22, "scenes/desk.png"),
    shot(51, "scenes/desk.png", "", actor("scenes/notebooks", (560, 170), drop=True)),
    shot(118, "scenes/desk.png", "", actor("scenes/notebooks", (560, 170)), actor("scenes/pencils", (320, 420), drop=True, start=158)),
    shot(202, "scenes/desk.png", "", actor("scenes/notebooks", (560, 170)), actor("scenes/pencils", (320, 420)), actor("scenes/books", (90, 330), drop=True)),
    shot(260, "scenes/desk.png", "Step 1: a ramp. Step 2: someone who doesn't mind crashing. Step 3: revenge.", actor("scenes/notebooks", (560, 170)), actor("scenes/pencils", (320, 420)), actor("scenes/books", (90, 330)), actor("scenes/plan", (144, 84), play=[0, 4], until=960)),
    shot(1042, "scenes/desk.png", "", actor("scenes/plan", (144, 84), index=4), actor("scenes/books", (320, 240), drop=True)),
    shot(1100, "scenes/ramp-top.png", "Day 1.", actor("scenes/penguin-push-dummy", (-160, 334), (450, 334), fps=12)),
]}
SCENES["story_outro"] = {"end": 1782, "shots": [
    shot(1, "scenes/sea-sunset.png", "", actor("obstacles/the-wall-kill", (320, 420), (320, 660), scale=[.12, .12]), actor("effects/splash", (320, 412), scale=[1, 2], start=40), actor("scenes/sea-front", (0, 0))),
    shot(330, "scenes/home.png", "And so The Wall was no more.", actor("scenes/penguin-walk", (880, 400), (420, 400), mirror=True, until=450)),
    shot(451, "scenes/room.png", "", actor("scenes/penguin-walk", (-60, 440), (300, 440), until=500)),
    shot(544, "scenes/room.png", "Time to tell the world.", actor("scenes/penguin-back-type", ROOM_SEAT, fps=10)),
    shot(606, "scenes/screen-forum.png", "", type={"slot": "post_1", "text": "I did it. I destroyed the iceberg. All of them, actually. Even the big one."}),
    shot(755, "scenes/screen-forum.png", "", type={"slot": "post_2", "text": "lol. you know there are more, right?"}),
    shot(886, "scenes/room.png", "", actor("scenes/penguin-closeup", (320, 266), index=0)),
    shot(931, "scenes/world-map.png", ""), shot(1010, "scenes/world-map.png", "", actor("scenes/penguin-closeup", (320, 266), index=1)),
    shot(1095, "scenes/room.png", "", actor("scenes/penguin-closeup", (320, 266), index=2)),
    shot(1176, "scenes/cellar.png", "He had hoped it wouldn't come to this.", actor("scenes/chest", (300, 424), index=0), actor("scenes/cloth", (300, 424), index=0), actor("scenes/penguin-walk-angry", (620, 446), (450, 446), mirror=True, until=1280)),
    shot(1292, "scenes/cellar.png", "", actor("scenes/chest", (300, 424), index=0), actor("scenes/cloth", (300, 424), play=[0, 3], until=1330)),
    shot(1365, "scenes/cellar.png", "", actor("scenes/chest", (300, 424), index=1), actor("scenes/rod", (300, 330), (300, 250)), actor("scenes/light-beam", (300, 362), start=1387)),
    shot(1472, "scenes/cellar.png", "", actor("scenes/chest", (300, 424), index=0), actor("scenes/penguin-walk-angry", (450, 446), index=0, mirror=True)),
    shot(1503, "scenes/cellar.png", "143,219 icebergs.", actor("scenes/penguin-closeup", (320, 266), index=2)),
    shot(1617, "scenes/home.png", "It's going to be a long week."),
    shot(1679, "scenes/home-door-open.png", "", actor("scenes/splinters", (304, 380), scale=[.4, 1.4], fade=True, until=1700), actor("scenes/penguin-push-chest", (320, 402), (1080, 402), fps=12)),
]}
SCENES["classic_outro"] = {"end": 1656, "shots": [
    shot(2, "scenes/sunset.png", "", actor("scenes/penguin-glide", (-80, 260), (420, 190), fps=2)),
    shot(315, "scenes/sunset.png", "They said penguins can't fly.", actor("scenes/penguin-glide", (420, 190), (760, 150), fps=2), actor("scenes/seagulls", (-40, 120), (640, 80), fps=6)),
    shot(413, "scenes/screen-forum.png", "", type={"slot": "post_1", "text": "Six thousand feet. No walls, no icebergs. I can fly."}),
    shot(517, "scenes/screen-forum.png", "", type={"slot": "post_2", "text": "pics or it didn't happen"}),
    shot(606, "scenes/room.png", "*ding dong*", actor("scenes/penguin-back", ROOM_SEAT)),
    shot(694, "scenes/room.png", "", actor("scenes/penguin-walk", (346, 452), (720, 452))),
    shot(803, "scenes/home.png", "", actor("scenes/penguin-walk", (304, 398), (470, 398), until=841)),
    shot(842, "scenes/crowd.png", "", actor("scenes/camera-flash", (180, 390), random=True)),
    shot(1100, "scenes/crowd.png", "It happened.", actor("scenes/camera-flash", (180, 390), random=True)),
    shot(1350, "ending/classic.png", "The end. For now."),
]}
SCENES["pacifist"] = {"end": 1628, "shots": [
    shot(1, "scenes/stratosphere.png", "", actor("scenes/dummy-reentry", (-260, 330), (760, 90), until=90)),
    shot(234, "scenes/stratosphere.png", "Some fly for revenge.", actor("scenes/dummy-reentry", (-260, 160), (760, 200), until=330)),
    shot(360, "scenes/stratosphere.png", "Some fly to break things."),
    shot(444, "scenes/stratosphere.png", "", actor("scenes/dummy-reentry", (-400, 240), (900, 250), scale=[1.8, 1.8], until=500)),
    shot(521, "scenes/sunset.png", "But one of them flew all this way without hurting anyone."),
    shot(626, "scenes/sunset.png", "Not one snowman. Not one iceberg. Until now.", actor("scenes/dummy-reentry", (-100, 60), (500, 300), rotation=[22, 22])),
    shot(808, "scenes/title-card.png"),
    shot(954, "scenes/town.png", "", actor("scenes/dummy-reentry", (-200, -160), (330, 290), rotation=[42, 42], start=1040, until=1106)),
], "branches": {"nonuke": [shot(1107, "scenes/town-crash.png", "Oops.")], "nuke": [shot(1281, "scenes/town-nuke.png", "", actor("scenes/mushroom-cloud", (320, 420), play=[0, 4], until=1480), flash=1295)], "finale": [shot(1500, "scenes/pacifist-finale.png", "At least it's quiet now.")]},
    "note": "at 1106 play `nonuke` until 1280 or `nuke` (payload 7) from 1281, then `finale`"}
SCENES["planet_crusher"] = {"end": 276, "shots": [
    shot(1, "scenes/space.png", "", actor("scenes/planet", (320, 250), index=0), actor("scenes/dummy-reentry", (120, -160), (320, 120), rotation=[60, 60], scale=[.8, .15], until=62)),
    shot(62, "scenes/space.png", "", actor("scenes/planet", (320, 250), play=[0, 5], until=226), actor("scenes/impact-ring", (320, 125), play=[0, 3]), actor("effects/planet-particle", (320, 125), count=25, start=85)),
    shot(226, "scenes/space.png", "", actor("scenes/planet-left", (320, 250), (250, 262), rotation=[0, -12]), actor("scenes/planet-right", (320, 250), (390, 240), rotation=[0, 10]), actor("effects/planet-particle", (320, 250), count=25)),
]}
