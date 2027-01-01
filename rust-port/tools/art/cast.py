"""The characters. Every figure stands on (0, 0) and is about 100 units tall, facing right."""
import math

from artkit import *

DARK, BODY = "#262627", "#454546"
BEAK = "#ffa800"

# Outlines traced from the pack's flight dummy (1024px space).
_DUMMY_OUT = ("M347 167C400 125 450 112 500 102C560 92 640 98 700 118C780 148 815 195 836 270C795 325 775 390 774 480"
              "C773 570 795 600 805 660C815 730 812 800 780 825C760 842 710 842 670 836C610 828 560 812 500 813"
              "C430 815 400 840 350 873C320 872 290 862 255 850C205 828 190 780 189 700C187 600 200 520 240 410"
              "C275 320 310 245 347 167Z")
_DUMMY_IN = ("M358 185C410 138 455 122 505 113C560 102 640 108 696 128C765 155 805 205 808 280C772 350 763 410 764 490"
             "C765 570 784 605 793 660C802 730 798 792 770 813C750 828 710 828 672 822C610 814 560 800 500 800"
             "C430 801 400 826 348 859C300 850 262 828 238 795C210 760 202 720 202 660C202 580 216 510 254 412"
             "C288 325 320 255 358 185Z")

FINISH = {
    # name: (body top, body middle, lower band, stitched cloth?, glint)
    "cloth": ("#8e8270", "#5c524c", "#443f39", True, None),
    "iron": ("#8f8f96", "#5f5f6c", "#4a4a58", False, "#ffffff"),
    "osmium": ("#7d7a80", "#6b5868", "#55405a", False, "#55c08a"),
    "dark": ("#4a4a4c", "#1c1c1e", "#0b0b0c", False, "#e8c24a"),
}


def _hatch(x, y, w, h, r, seed):
    q = rng(seed)
    out = ""
    for i in range(7):
        a = x + w * i / 6
        out += curve([(a + q.uniform(-3, 3), y - 6), (a - 5, y + h * .5), (a + q.uniform(-8, 8), y + h + 6)], "#2b2824", 4, opacity=.6)
    for i in range(6):
        b = y + h * i / 5
        out += curve([(x - 8, b + q.uniform(-3, 3)), (x + w * .5, b + 6), (x + w + 8, b - q.uniform(0, 14))], "#2b2824", 4, opacity=.6)
    return g(out, tf=f"rotate({r} {x + w / 2} {y + h / 2})")


def _cross(x, y, s, r=0):
    arm = "M-10 -56C2 -50 14 -4 22 44C18 56 4 56 0 50C-8 30 -14 -20 -14 -44C-14 -52 -12 -56 -10 -56Z"
    bar = "M-66 34C-60 28 -8 4 52 -26C60 -26 58 -14 54 -10C30 8 -20 34 -58 44C-66 44 -68 38 -66 34Z"
    return at(x, y, path(arm, "#111112", None), path(bar, "#111112", None), s=s, r=r)


def dummy(finish="cloth", feet=True, extra=""):
    """The stuffed flight dummy. `extra` is drawn over it in the traced 1024px space."""
    top, mid, low, cloth, glint = FINISH[finish]
    p = ""
    if feet:
        gold = lin("#7a6230", "#c9ab57")
        p += path("M378 850C390 885 410 905 455 922C485 912 500 870 502 800L380 800Z", gold, "#6b5323", 10)
        p += path("M578 815C590 850 625 885 680 886C712 884 716 868 712 830L580 800Z", gold, "#6b5323", 10)
    p += path(_DUMMY_OUT, "#2e2e2f", None)
    p += path(_DUMMY_IN, lin((0, top), (.62, mid), (1, mid), box=(560, 100, 500, 740)), None)
    band = "M190 530C260 640 380 742 525 742C650 742 740 680 830 610L830 900L180 900Z"
    p += clip(_DUMMY_IN, path(band, lin(low, "#3b342f" if cloth else low, a=0), None, opacity=.92))
    if cloth:
        p += clip(_DUMMY_IN, _hatch(222, 670, 130, 140, 20, 4) + _hatch(596, 610, 170, 90, -10, 5))
        seam = [(468, 122), (420, 205), (372, 300), (335, 390), (313, 480), (309, 580), (318, 670), (345, 770), (378, 848)]
        for i, (x, y) in enumerate([(438, 172), (426, 190), (408, 220), (396, 250), (380, 292), (364, 318), (351, 350),
                                    (340, 405), (327, 448), (310, 480), (306, 526), (307, 562), (318, 600), (318, 636),
                                    (334, 672), (352, 718), (360, 750)]):
            t = [35, 5, 0, 30, 40, 40, 0, 0, 0, 0, -8, -8, -12, -12, -25, -20, -25][i]
            p += at(x, y, line([(-16, 0), (17, 0)], "#2b2b2b", 7), r=t)
        p += curve(seam, "#000", 9, stroke_dasharray="64 5")
    else:
        p += clip(_DUMMY_IN, path("M200 560C300 420 600 330 830 420L830 60L200 60Z", "#fff", None, opacity=.07))
        p += circ(480, 205, 120, rad((0, glint, .9), (.35, glint, .35), (1, glint, 0)), None)
        p += circ(478, 200, 14, "#fff", None, opacity=.9)
    p += _cross(557, 332, 1) + _cross(727, 390, .7, 4)
    p += path("M588 448C598 415 625 392 660 401C664 420 655 450 640 474C618 480 598 470 588 448Z",
              lin("#c8b878", "#cda94a", a=60), "#2b2616", 9)
    p += path("M622 404C612 425 616 450 634 472", None, "#2b2616", 8)
    p += extra
    return g(p, tf="scale(.12048) translate(-512 -873)")


# --- the penguin -------------------------------------------------------------------------------

def _eye(x, y, r=5.4, look=(0, 0), mood="calm"):
    if mood == "closed":
        return curve([(x - r, y), (x, y + r * .55), (x + r, y)], "#0c0c0d", 2.2)
    if mood == "star":
        return poly(star(x, y, r * 1.6, r * .7, 5), "#ffd21f", "#0c0c0d", 1.4)
    out = ""
    if mood in ("wide", "angry"):
        out += circ(x, y, r * 1.45, "#fff", "#0c0c0d", 1.2)
    x, y = x + look[0], y + look[1]
    out += circ(x, y, r, "#050506", None)
    out += path(f"M{n(x - r * .2)} {n(y - r * .45)}q{n(r * .45)} {n(-r * .1)} {n(r * .75)} {n(r * .28)}", None, "#fff", r * .26)
    return out


def _wraps(d, fill, lines, sw):
    return path(d, fill, DARK, sw * 1.9) + path(d, fill, "#a6a6a6", .8) + "".join(line(l, "#9a9a9a", .75) for l in lines)


def penguin(bandage=True, mood="calm", look=(0, 0), wings="down", beak="shut", feet=False, sw=2.7, extra=""):
    """Front view, as on the main menu of the pack."""
    dark = path
    p = ""
    if feet:
        for x in (-17, 17):
            p += path(f"M{x - 13} 0C{x - 12} -9 {x + 12} -9 {x + 13} 0C{x + 6} 3 {x - 6} 3 {x - 13} 0Z", "#f59a00", DARK, sw * .7)
    wing_l = {"down": [(-33, -64), (-39, -48), (-41, -32), (-38, -20), (-33, -17), (-30, -30)],
              "up": [(-31, -62), (-46, -76), (-57, -92), (-60, -90), (-55, -70), (-32, -44)],
              "out": [(-32, -62), (-48, -60), (-62, -52), (-63, -48), (-50, -46), (-32, -42)],
              "hips": [(-33, -62), (-48, -50), (-50, -42), (-42, -34), (-33, -28), (-31, -42)]}[wings]
    for k in (1, -1):
        w = [(x * k, y) for x, y in wing_l]
        p += blob(w, BODY, DARK, sw)
    body = "M0 -100C28 -100 34 -78 36 -58C38 -40 40 -26 34 -16C24 -3 10 0 -2 0C-16 0 -30 -6 -35 -17C-38 -30 -37 -44 -35 -58C-33 -78 -28 -100 0 -100Z"
    p += path(body, BODY, DARK, sw * 1.35)
    p += path("M-26 -8C-30 -26 -29 -40 -23 -50C-16 -59 -8 -62 0 -62C10 -62 20 -56 25 -46C29 -37 29 -26 27.5 -14C16 -2 -8 0 -26 -8Z",
              "#fff", "#6c6c6c", .9)
    if bandage:
        band = "M-34 -63C-32 -74 -28 -86 -24 -88L-15 -97C-4 -101 6 -100.5 11 -99L19 -96L25 -88L31 -75L34.5 -60C33 -58.6 31 -59 29 -61C12 -76 -14 -76 -32 -62.5C-34 -61.5 -34.5 -62 -34 -63Z"
        p += _wraps(band, lin("#ffffff", "#b2b2b2", a=30),
                    [[(-15, -96), (18, -96)], [(-24, -88), (22, -75)], [(-19, -86.5), (24, -88.3)],
                     [(-29.5, -78), (-6, -74)], [(-20, -76.8), (30.5, -75)]], sw * .62)
    ex, ey = 7.2, -67
    p += _eye(-ex, ey, 2.7, look, mood) + _eye(ex, ey, 2.7, look, mood)
    if mood == "angry":
        p += line([(-12, -73.5), (-3, -70)], "#0c0c0d", 2.2) + line([(12, -73.5), (3, -70)], "#0c0c0d", 2.2)
    if mood == "sad":
        p += line([(-12, -70.5), (-4.5, -73.5)], "#0c0c0d", 1.6) + line([(12, -70.5), (4.5, -73.5)], "#0c0c0d", 1.6)
    if beak == "open":
        p += path("M-3.6 -63.5C-3 -57 -1 -53.5 0 -53.5C1 -53.5 3 -57 3.6 -63.5Z", "#7c1022", "#5a0b18", .5)
        p += path("M-4.2 -65C-2 -67.5 2 -67.5 4.2 -65C3 -62 -3 -62 -4.2 -65Z", BEAK, "#c97f00", .4)
    else:
        p += path("M-4 -65C-2 -67.2 2 -67.2 4 -65C3 -61 1 -58 0 -57.4C-1.4 -58 -3.4 -61 -4 -65Z", BEAK, None)
    return g(p + extra)


def penguin_side(bandage=True, mood="calm", step=0, wing=0, beak="shut", lean=0, look=(0, 0), sw=2.7, extra="", feet=True):
    """Side view, facing right. `step` 0..7 is a waddle cycle, `wing` swings the arm (degrees, + forward)."""
    p = ""
    t = 2 * math.pi * step / 8
    if feet:
        for k, ph in ((0, 0), (1, math.pi)):
            fx, fy = 7 * math.sin(t + ph), -max(0, 5 * math.cos(t + ph))
            if step == 0 and k == 0:
                fx, fy = 4, 0
            if step == 0 and k == 1:
                fx, fy = -5, 0
            p += path(f"M{n(fx - 11)} {n(fy)}C{n(fx - 9)} {n(fy - 8)} {n(fx + 6)} {n(fy - 8)} {n(fx + 17)} {n(fy)}C{n(fx + 9)} {n(fy + 2.6)} {n(fx - 5)} {n(fy + 2.6)} {n(fx - 11)} {n(fy)}Z",
                      "#f59a00" if k else "#c77c00", DARK, sw * .7)
    body = "M2 -100C24 -100 34 -84 35 -68C40 -52 41 -34 38 -20C34 -6 18 -2 0 -2C-20 -2 -34 -6 -37 -18C-40 -38 -36 -62 -28 -80C-22 -92 -12 -100 2 -100Z"
    p += path(body, lin("#525253", BODY, "#3a3a3b"), DARK, sw * 1.35)
    white = "M36 -61C42 -46 42 -30 38 -18C34 -7 22 -4 8 -4C4 -26 8 -48 20 -57C26 -61 32 -62 36 -61Z"
    p += clip(body, path(white, "#fff", "#6c6c6c", .9))
    p += clip(body, path("M-30 -60C-26 -82 -12 -96 6 -96C-10 -90 -20 -76 -24 -52Z", "#fff", None, opacity=.09))
    if bandage:
        band = "M-33 -66C-30 -80 -22 -92 -13 -97C-2 -101.5 12 -101 20 -96L29 -87L34 -74C34 -72 32 -71.4 30 -72C12 -80 -10 -76 -30 -63C-33 -62 -33.6 -64 -33 -66Z"
        p += _wraps(band, lin("#ffffff", "#b6b6b6", a=30),
                    [[(-14, -96), (27, -89)], [(-26, -84), (30, -82)], [(-29, -76), (22, -92)], [(-31, -70), (4, -77)]], sw * .62)
    if beak == "open":
        p += path("M33 -64L48 -57C44 -53 38 -53 33 -56Z", "#d98a00", "#8a5600", .7)
        p += path("M33 -70C40 -72 47 -70 52 -65C46 -62 39 -61 33 -62Z", BEAK, "#c97f00", .7)
    elif beak == "ahead":  # chin up, for flying on the belly
        p += path("M23 -88C26 -97 32 -104 41 -108C44 -98 42 -87 35 -78Z", BEAK, "#c97f00", .7) + line([(29, -84), (40, -106)], "#c97f00", .8)
    else:
        p += path("M33 -70C40 -72 47 -69 52 -63C46 -58 39 -57 33 -59Z", BEAK, "#c97f00", .7)
    p += _eye(22, -68, 3.4, look, mood)
    if mood == "angry":
        p += line([(16, -76), (28, -71.5)], "#0c0c0d", 2.4)
    if mood == "sad":
        p += line([(16, -73), (26, -77)], "#0c0c0d", 1.8)
    arm = "M-8 -58C0 -60 5 -55 5 -48C6 -36 4 -24 -2 -17C-6 -14 -9 -16 -11 -22C-14 -34 -14 -54 -8 -58Z"
    p += at(-5, -55, g(path(arm, "#4d4d4e", DARK, sw * .8), tf="translate(5 55)"), r=-wing)
    p += extra
    return g(p, tf=f"rotate({lean})") if lean else g(p)


def penguin_back(bandage=True, sw=2.7):
    p = ""
    for x in (-15, 15):
        p += path(f"M{x - 12} 0C{x - 10} -8 {x + 10} -8 {x + 12} 0Z", "#c77c00", DARK, sw * .7)
    for k in (1, -1):
        p += blob([(x * k, y) for x, y in [(-33, -64), (-39, -48), (-41, -32), (-38, -20), (-33, -17), (-30, -30)]], BODY, DARK, sw)
    body = "M0 -100C28 -100 34 -78 36 -58C38 -40 40 -26 34 -16C24 -3 10 0 -2 0C-16 0 -30 -6 -35 -17C-38 -30 -37 -44 -35 -58C-33 -78 -28 -100 0 -100Z"
    p += path(body, lin("#4e4e4f", "#3c3c3d"), DARK, sw * 1.35)
    if bandage:
        band = "M-35 -60C-32 -74 -28 -86 -24 -88L-15 -97C-4 -101 6 -100.5 11 -99L19 -96L25 -88L31 -75L35.5 -59C14 -53 -14 -53 -35 -60Z"
        p += _wraps(band, lin("#ffffff", "#b2b2b2", a=30),
                    [[(-15, -96), (18, -96)], [(-24, -88), (28, -80)], [(-28, -78), (26, -86)], [(-32, -68), (33, -70)]], sw * .62)
    return g(p)
