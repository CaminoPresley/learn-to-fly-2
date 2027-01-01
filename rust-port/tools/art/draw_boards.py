"""Challenge board, medal case, Bonus Shop, map, results and ending."""
import cast
from artkit import *
from draw_menu import big_penguin, peak, snowfield
from uikit import *

RED, GREEN, GOLD = "#c2281f", "#2d7a22", "#d39a17"

# --- challenge board ---------------------------------------------------------------------------


def challenge_board():
    p = rect(0, 0, 640, 480, "#3b2a1c", None) + wood_grain(0, 0, 640, 480, 21, 80, ("#7a5636", "#5b3d24"), vertical=True)
    p += shadow(cork(20, 40, 600, 424, 5), dx=0, dy=4, sd=5) + frame(14, 34, 612, 436, 13)
    p += at(320, 26, shadow(rect(-150, -20, 300, 40, lin("#fffdf4", "#ece2c8"), INK, 2, 4), dx=0, dy=2, sd=2) + text(0, 11, "CHALLENGES", 28, "head", INK, "middle", letter_spacing=1) + pin(-138, -9) + pin(138, -9, "#2f86d8"))
    return p


GRID = dict(x=36, y=56, w=82, h=62)
asset("boards/challenges.png", 640, 480, challenge_board(), "challenge board; 35 challenges in Story, 26 in Classic",
      layout={"cells": {"at": [GRID["x"], GRID["y"]], "step": [GRID["w"], GRID["h"]], "columns": 7}, "back": [526, 422],
              "hint": {"name": slot(58, 376, 236, 26, "head", 19, INK, "left", "middle"), "difficulty": slot(300, 376, 150, 26, "ui", 14, "#6b5f49", "right", "middle"), "stars": [468, 389], "star_step": 17,
                       "description": slot(58, 404, 316, 40, "ui", 15, "#4b4032"), "reward": slot(380, 404, 130, 30, "head", 20, GREEN, "right", "middle")}, "hint_art": {"art": "boards/challenge-hint.png", "stage": [34, 370]}})
asset("boards/challenge-hint.png", 588, 98, paper(0, 0, 572, 84, curl=False) + pin(10, 6) + pin(562, 6), "note at the bottom of the board", anchor=(6, 4))


def tile(state):
    fill = {"todo": ("#f3ead2", "#d5c49a"), "done": ("#d9f7b8", "#8fd25e"), "over": ("#ffffff", "#ffe08a"), "over-done": ("#f4ffe6", "#b6ee86")}[state]
    p = shadow(path(rr(0, 0, 74, 54, 6), lin(*fill), INK, 2.2), dx=0, dy=2, sd=1.6)
    if "done" in state:
        p += at(64, 44, circ(0, 0, 8.4, "#3fbf2e", INK, 1.4) + path("M-4 0L-1 3.4L4.4 -3.6", None, "#fff", 2.4))
    return p


TILES = ("todo", "done", "over", "over-done")
asset("boards/challenge-tile.png", 82, 62, [tile(s) for s in TILES], "one challenge; frames todo, done, todo+mouse, done+mouse", anchor=(4, 4), scale=3, layout={"states": list(TILES), "icon": [37, 27]})

arrow = lambda x0, y0, x1, y1, c, w=3.4: line([(x0, y0), (x1, y1)], INK, w + 2.6) + line([(x0, y0), (x1, y1)], c, w)


def head(x, y, r, c):
    d = poly([(0, 0), (-9, -6), (-9, 6)], c, INK, 1.4)
    return at(x, y, d, r=r)


def rule_icon(rule):
    snow = path("M-20 13Q0 9 20 13V17H-20Z", "#ffffff", INK, 1.2)
    if rule == "distance":
        return arrow(-17, 2, 10, 2, "#ff7a5a") + head(19, 2, 0, "#ff7a5a") + "".join(line([(x, 9), (x, 14)], INK, 1.8) for x in (-17, -8, 1, 10, 19)) + line([(-17, 14), (19, 14)], INK, 1.8)
    if rule == "altitude":
        return at(0, 0, arrow(-6, 15, -6, -6, "#4aa8f0") + head(-6, -16, -90, "#4aa8f0")) + path("M4 -8a4 4 0 0 1 7 -2a4 4 0 0 1 6 5a3 3 0 0 1 -1 5H4a4 4 0 0 1 0 -8Z", "#fff", INK, 1.3)
    if rule == "speed":
        return path("M-17 9A17 17 0 0 1 17 9Z", lin("#ffffff", "#d3dae0"), INK, 2) + path("M7 -6A17 17 0 0 1 15 6L10 8A12 12 0 0 0 4 -3Z", "#ff5a48", None) + "".join(line([(13 * math.cos(math.radians(a)), 9 + 13 * math.sin(math.radians(a))), (16 * math.cos(math.radians(a)), 9 + 16 * math.sin(math.radians(a)))], INK, 1.4) for a in range(190, 360, 32)) \
            + line([(0, 8), (9, -2)], INK, 2.6) + circ(0, 8, 3, INK, None)
    if rule == "duration":
        return circ(0, 1, 15, lin("#ffffff", "#d3dae0"), INK, 2.2) + rect(-3, -20, 6, 6, "#c9ccd1", INK, 1.4) + line([(0, 1), (0, -8)], INK, 2.4) + line([(0, 1), (7, 5)], RED, 2.2) + "".join(circ(11.4 * math.cos(a * math.pi / 2), 1 + 11.4 * math.sin(a * math.pi / 2), 1.1, INK, None) for a in range(4))
    if rule.startswith("destroy"):
        k = int(rule[-1])
        from draw_hud import mini
        return at(0, 0, clip("M-21 -19H21V17H-21Z", mini(k)), s=.92) + (snow if k != 3 else "") + at(12, 8, line([(-6, -6), (6, 6)], INK, 6.4) + line([(6, -6), (-6, 6)], INK, 6.4) + line([(-6, -6), (6, 6)], "#ff4a3a", 3.6) + line([(6, -6), (-6, 6)], "#ff4a3a", 3.6))
    if rule == "combo":
        return poly(star(0, 0, 19, 9, 9, jitter=.12, seed=3), "#ff8a1c", INK, 1.8) + poly(star(0, 0, 11, 6, 9, seed=5), "#ffe14a", None)
    if rule == "bounces":
        return path("M-18 10Q-11 -14 -4 10Q3 -8 9 10Q12 0 16 2", None, INK, 2.4, stroke_dasharray="4 3") + circ(17, -3, 4.6, "#8e8270", INK, 1.6) + path("M-20 12q5 -4 10 0t10 0t10 0t10 0V18H-20Z", "#4aa8f0", INK, 1.3)
    if rule == "reverse":
        return path("M14 10C20 -12 -2 -16 -8 -4", None, INK, 6) + path("M14 10C20 -12 -2 -16 -8 -4", None, "#b06ae0", 3.4) + head(-13, 6, 112, "#b06ae0")
    return rect(-20, -5, 40, 22, lin("#5cb8f0", "#1f5f9a"), INK, 1.6) + path("M-20 -5q5 -4 10 0t10 0t10 0t10 0", None, "#fff", 1.6) + arrow(0, -18, 0, 4, "#ffd24a") + head(0, 13, 90, "#ffd24a")


RULES = [("distance", i) for i in range(1, 6)] + [("altitude", i) for i in range(1, 6)] + [("speed", i) for i in range(1, 6)] + [("duration", i) for i in range(1, 6)] \
    + [(f"destroy{i}", 0) for i in range(5)] + [("combo", i) for i in range(2, 6)] + [("bounces", 1), ("bounces", 2), ("reverse", 1), ("reverse", 2), ("dive", 1), ("dive", 2)]


def challenge_icon(rule, level):
    p = rule_icon(rule)
    if rule == "combo":
        return p + text(0, 7, f"{level}x", 17, "head", "#fff", "middle", stroke=INK, sw=3)
    return p + (text(-22, -9, level, 14, "head", "#fff", "middle", stroke=INK, sw=2.8) if level else "")


asset("boards/challenge-icons.png", 56, 46, [challenge_icon(*r) for r in RULES], "icon of each challenge, frame = challenge index 0-34; also for hud/popup-challenge", anchor=(30, 24), cols=7, scale=3)
asset("boards/star.png", 18, 18, [poly(star(0, .6, 7.6, 3.4, 5), c, INK, 1.4) for c in ("#cbbd9a", "#ffc82e")], "difficulty star; frames off, on", anchor=(9, 9), scale=4)

# --- medal case --------------------------------------------------------------------------------


def medal_case():
    p = wood_grain(0, 0, 640, 480, 31, 80, ("#6b4a2e", "#4a301b"), vertical=False)
    p += shadow(path(rr(14, 14, 612, 360, 12), lin("#8a5a34", "#55341b"), INK, 3), dx=0, dy=5, sd=6)
    p += path(rr(26, 26, 588, 336, 7), rad(("0", "#8d1f2c"), ("1", "#4a0a14"), r=.75), INK, 2.4) + path(rr(26, 26, 588, 14, 7), "#000", None, opacity=.35)
    for r in range(5):
        for c in range(10):
            p += path(rr(36 + c * 57, 38 + r * 64, 53, 58, 6), "#000", None, opacity=.2) + path(rr(36 + c * 57, 38 + r * 64, 53, 58, 6), None, "#b8525f", .8, opacity=.5)
    for x, y in ((14, 14), (626, 14), (14, 374), (626, 374)):
        sx, sy = (1 if x < 300 else -1), (1 if y < 200 else -1)
        p += at(x, y, path("M-2 -2H36L30 6Q12 10 10 28L-2 36Z", lin("#ffe07a", "#b8801a"), INK, 2) + circ(9, 8, 2, "#7a5200", None), sx=sx, sy=sy)
    return p


asset("boards/medals.png", 640, 480, medal_case(), "medal case; draw a medal that is not earned yet in flat black at 35% opacity",
      layout={"cells": {"at": [36, 38], "step": [57, 64], "columns": 10, "size": [53, 58], "icon": 50}, "back": [524, 432], "hint_art": {"art": "boards/medal-hint.png", "stage": [16, 384]}})
asset("boards/medal-hint.png", 498, 96, path(rr(0, 0, 486, 84, 7), lin("#fffdf4", "#ece0c0"), INK, 2.4) + path(rr(7, 7, 70, 70, 6), rad(("0", "#8d1f2c"), ("1", "#4a0a14"), r=.75), INK, 1.8) + line([(88, 32), (476, 32)], "#c9b98f", 1.2), "what the mouse is over", anchor=(3, 3),
      layout={"icon": [10, 10, 64, 64], "name": slot(88, 7, 270, 24, "head", 18, INK, "left", "middle"), "reward": slot(360, 7, 116, 24, "head", 17, "#1f5fae", "right", "middle"), "description": slot(88, 36, 388, 24, "ui", 15, "#4b4032"), "progress": slot(88, 60, 388, 18, "ui", 13, "#8b7a55")})


def lid():
    p = path(rr(0, 0, 612, 360, 12), lin("#a56f42", "#6a4224"), INK, 3) + clip(rr(3, 3, 606, 354, 10), wood_grain(0, 0, 612, 360, 41, 60, ("#a56f42", "#6e4526")))
    p += path(rr(24, 24, 564, 312, 8), None, "#3c2614", 2.4) + path(rr(28, 28, 556, 304, 7), None, "#d6a468", 1.2, opacity=.6)
    p += at(306, 170, circ(0, 0, 66, lin("#ffe07a", "#b8801a"), INK, 3) + circ(0, 0, 54, None, "#8a5c0a", 2) + poly(star(0, 2, 46, 20, 5), lin("#fff6c4", "#f0b72a"), "#8a5c0a", 2)) + text(306, 282, "MEDALS", 34, "head", "#ffe07a", "middle", stroke=INK, sw=5, letter_spacing=3)
    return p + at(306, 356, rect(-24, -20, 48, 34, lin("#ffe07a", "#b8801a"), INK, 2.4, 4) + circ(0, -6, 4, INK, None) + rect(-1.8, -6, 3.6, 12, INK, None))


asset("boards/medal-lid.png", 624, 384, lid(), "closed lid; scale its height to 0 towards the top edge to open the case", anchor=(6, 6), layout={"stage": [14, 14]})

# --- Bonus Shop --------------------------------------------------------------------------------


def walrus():
    """The shopkeeper."""
    skin = lin("#a9795c", "#6f4733")
    p = path("M-62 4C-70 -60 -52 -112 0 -112C52 -112 70 -60 62 4Z", skin, INK, 3)
    p += path("M-36 4C-40 -30 -26 -56 0 -56C26 -56 40 -30 36 4Z", "#c79a7c", None, opacity=.65)
    p += circ(-20, -82, 5, "#141414", None) + circ(20, -82, 5, "#141414", None) + circ(-18.4, -84, 1.7, "#fff", None) + circ(21.6, -84, 1.7, "#fff", None)
    p += path("M-30 -94Q-21 -99 -12 -94M12 -94Q21 -99 30 -94", None, INK, 3)
    p += path("M-10 -52L-14 -18Q-10 -13 -6 -18L-2 -52ZM10 -52L14 -18Q10 -13 6 -18L2 -52Z", lin("#ffffff", "#d9d0b8"), INK, 2)
    p += path("M0 -72C-10 -80 -34 -74 -33 -58C-32 -46 -10 -44 0 -54C10 -44 32 -46 33 -58C34 -74 10 -80 0 -72Z", lin("#d9b196", "#a87f63"), INK, 2.4) + path("M-8 -73Q0 -79 8 -73Q6 -65 0 -64Q-6 -65 -8 -73Z", "#3a241a", INK, 1.4)
    p += "".join(circ(x, y, 1.1, "#5b3a28", None) for x, y in ((-22, -62), (-15, -58), (-24, -55), (22, -62), (15, -58), (24, -55))) + "".join(curve([(s * 28, y), (s * 44, y + d), (s * 54, y + d * 2.4)], "#4a3022", 1.1) for s in (-1, 1) for y, d in ((-62, -2), (-58, 1), (-54, 3)))
    return p + path("M-52 -100C-40 -122 40 -122 52 -100Q0 -112 -52 -100Z", lin("#2f86d8", "#1b559c"), INK, 2.4) + path("M34 -106Q62 -106 70 -96Q56 -94 44 -100Z", "#1b559c", INK, 2.2) + text(0, -107, "BP", 11, "head", "#ffe14a", "middle")


def bonus_shop():
    p = wood_grain(0, 0, 640, 480, 51, 64, ("#4d6f8f", "#36526d"), vertical=True) + rect(0, 0, 640, 480, rad(("0", "#fff", .16), ("1", "#000", .38), at=(.35, .3), r=.85), None)
    stripe = "".join(path(f"M{x} -4H{x + 40}V34Q{x + 20} 50 {x} 34Z", lin(*(("#ff6a5a", "#c22a1c") if i % 2 else ("#ffffff", "#d5dbe0"))), INK, 2) for i, x in enumerate(range(0, 640, 40)))
    for y in (152, 252, 352):
        p += rect(10, y, 420, 10, lin("#c2925f", "#8a5f39"), INK, 2) + rect(12, y + 11, 416, 7, "#000", None, opacity=.25)
    p += at(534, 312, walrus(), s=1.05)
    p += path("M426 300H640V480H426Z", lin("#b07d4c", "#6e4827"), INK, 2.6) + rect(420, 294, 226, 14, lin("#d9a873", "#a3733f"), INK, 2.4) + "".join(line([(x, 310), (x, 480)], "#4b301a", 1.4) for x in range(470, 640, 44))
    p += rect(0, 392, 426, 88, lin("#8a5f39", "#4a2f1b"), INK, 2.4) + rect(0, 386, 430, 10, lin("#d9a873", "#a3733f"), INK, 2)
    return p + stripe + at(320, 26, shadow(rect(-120, -20, 240, 40, lin("#ffe99a", "#f0b72a"), INK, 2.6, 6), dx=0, dy=3, sd=2) + text(0, 11, "BONUS SHOP", 28, "head", INK, "middle", letter_spacing=1))


asset("bonus-shop/background.png", 640, 480, bonus_shop(), "Bonus Shop with its keeper",
      layout={"cells": {"at": [18, 66], "step": [102, 100], "columns": 4, "size": [94, 86]}, "music": {"at": [16, 404], "step": [51, 0], "size": [46, 34], "title": slot(16, 442, 410, 30, "ui", 13, "#ffe9b8", "left", "middle")},
              "bubble": {"art": "bonus-shop/bubble.png", "stage": [438, 58]}, "points": {"art": "bonus-shop/points.png", "stage": [446, 322]}, "medals": [446, 388], "back": [524, 436]})


def shelf_box(state):
    col = {"idle": ("#fff", .16), "over": ("#ffe14a", .5), "down": ("#ffb21f", .55)}[state]
    p = path(rr(0, 0, 94, 86, 7), col[0], None, opacity=col[1])
    if state != "idle":
        p += path(rr(0, 0, 94, 86, 7), None, "#ffe14a", 2)
    return p + shadow(path(rr(18, 68, 58, 18, 3), lin("#fffdf4", "#e6dabd"), INK, 1.6), dx=0, dy=1, sd=1, op=.4)


asset("bonus-shop/item.png", 98, 92, [shelf_box(s) for s in STATES[:3]], "shelf space with price tag, under a bonus-upgrades image; frames idle, over, down", anchor=(2, 2), scale=3,
      layout={"icon": [14, 0, 66, 66], "price": slot(18, 68, 58, 18, "head", 12.5, "#1f5fae", "center", "middle")})
asset("bonus-shop/sold.png", 92, 46, at(0, 0, rect(-38, -13, 76, 26, "#ffffff", None, r=4, opacity=.8) + rect(-38, -13, 76, 26, None, RED, 3, 4) + text(0, 7.6, "SOLD", 21, "head", RED, "middle", letter_spacing=2), r=-12), "over an item that is sold out", anchor=(46, 23), scale=3, layout={"at": [47, 36]})
asset("bonus-shop/limit.png", 440, 100, at(0, 0, poly([(-190, -22), (190, -26), (194, 20), (-186, 26)], lin("#ffe14a", "#f0b01a"), INK, 2.6) + clip("M-190 -22L190 -26L194 20L-186 26Z", *[poly([(x, -40), (x + 16, -40), (x - 24, 40), (x - 40, 40)], INK, None, opacity=.92) for x in (-190, -160, 190, 222)])
      + text(0, 11, "SPENDING LIMIT REACHED", 27, "head", INK, "middle", letter_spacing=1), r=-5), "taped across the shelves once 2,500 points are spent", anchor=(220, 50), layout={"stage": [220, 220]})
asset("bonus-shop/bubble.png", 206, 146, shadow(path("M10 0H184Q194 0 194 10V104Q194 114 184 114H112L98 132L88 114H10Q0 114 0 104V10Q0 0 10 0Z", lin("#ffffff", "#e8f2f8"), INK, 2.4), dx=0, dy=2, sd=2), "what the keeper says about an item", anchor=(5, 5),
      layout={"title": slot(10, 6, 174, 20, "head", 14.5, INK, "left", "middle"), "text": slot(10, 28, 174, 80, "ui", 13, "#3a4550")})
asset("bonus-shop/points.png", 190, 58, path(rr(0, 0, 180, 48, 7), lin("#16231a", "#050a06"), INK, 2.4) + circ(25, 24, 16, lin("#ffe88a", "#d39a17"), INK, 1.8) + text(25, 30, "BP", 15, "head", "#6b4504", "middle") + text(50, 17, "BONUS POINTS", 10, "head", "#6fae76"), "Bonus Points of the player", anchor=(4, 4),
      layout={"text": slot(48, 18, 122, 26, "head", 21, "#8dff9a", "right", "middle")})

TAPES = [("BASIC", "#9aa5ac"), ("ROCK", "#d8342a"), ("SURF", "#2fb4e0"), ("FUNK", "#b14ad0"), ("TECHNO", "#35c95a"), ("HIP HOP", "#f0902a"), ("SMOOTH", "#4a6ae0"), ("OLD", "#8a6a45")]


def cassette(i, state):
    name, c = TAPES[i]
    p = shadow(path(rr(0, 0, 46, 30, 3), lin("#4d5056", "#1d1e21"), INK, 1.8), dx=0, dy=1.5, sd=1) + rect(3.5, 3.5, 39, 17, "#f7f2e4", INK, .9, 1.5) + rect(3.5, 3.5, 39, 7.6, c, None, r=1.5)
    p += text(23, 9.8, name, 6.6, "head", "#fff", "middle") + rect(12, 12, 22, 7, "#2a2b2e", INK, .8, 3) + circ(17, 15.5, 2.2, "#f2f3f4", None) + circ(29, 15.5, 2.2, "#f2f3f4", None) + path("M11 30L14 23H32L35 30Z", "#33353a", INK, .9)
    if state == "over":
        p += path(rr(-1, -1, 48, 32, 4), None, "#ffe14a", 2.6)
    if state == "owned":
        p += at(40, 26, circ(0, 0, 6, "#3fbf2e", INK, 1.2) + path("M-3 0L-.8 2.4L3.2 -2.6", None, "#fff", 1.8))
    if state == "playing":
        p += path(rr(-1, -1, 48, 32, 4), None, "#8dff9a", 2.6) + at(40, 26, circ(0, 0, 6, "#3fbf2e", INK, 1.2) + poly([(-2, -3), (3.4, 0), (-2, 3)], "#fff", None))
    return p


asset("bonus-shop/tapes.png", 54, 40, [cassette(i, s) for s in ("idle", "over", "owned", "playing") for i in range(8)], "music packs: 8 columns in shop order; rows idle, over, owned, selected", anchor=(3, 3), cols=8, scale=4)


def ramp_tool():
    p = board(0, 0, 400, 270, seed=61, plank=45) + text(200, 32, "RAMP ANGLE TOOL", 22, "head", "#fff", "middle", stroke=INK, sw=4)
    p += rect(18, 48, 270, 166, lin("#7dbde8", "#e4f3fb"), INK, 2.4, 4) + clip("M18 48H288V214H18Z", path("M18 196Q150 186 288 196V216H18Z", "#ffffff", "#a9bccb", 1.2))
    p += path(rr(324, 48, 30, 130, 8), "#2b2016", INK, 2.2) + path(rr(334, 54, 10, 118, 5), "#5a4631", None) + "".join(line([(356, 56 + i * 11.2), (356 + (12 if i % 5 == 0 else 7), 56 + i * 11.2)], "#ffe9b8", 1.4) for i in range(11))
    return p


asset("bonus-shop/ramp-tool.png", 414, 284, ramp_tool(), "ramp angle tool; the slider handle's y runs from 2 to 114 as in the script", anchor=(6, 5),
      layout={"stage": [120, 100], "preview": {"rect": [18, 48, 270, 166], "lip_at": [40, 150], "scale": .72, "note": "draw ramps/lip-NNN.png here, clipped to the rect"}, "handle": {"art": "bonus-shop/ramp-handle.png", "x": 339, "y": 55, "range": [2, 114]},
              "angle": slot(300, 186, 82, 26, "head", 18, "#ffe9b8", "center", "middle"), "reset": [18, 224], "done": [282, 224]})
asset("bonus-shop/ramp-handle.png", 46, 24, path(rr(-19, -8, 38, 16, 5), lin("#ff9384", "#c22a1c"), INK, 2.2) + "".join(line([(-10, y), (10, y)], "#7a160e", 1.2) for y in (-3, 0, 3)), "slider handle", anchor=(23, 12), scale=3)


def tv():
    p = rect(0, 0, 640, 480, "#1d1712", None) + wood_grain(0, 0, 640, 480, 71, 80, ("#4a3524", "#33231a"), vertical=True) + rect(0, 396, 640, 84, lin("#6e4a2c", "#3a2414"), INK, 2.6)
    p += line([(250, 30), (320, 62), (400, 22)], INK, 5) + line([(250, 30), (320, 62), (400, 22)], "#aab1b8", 2.4) + circ(250, 30, 4, "#d6dade", INK, 1.6) + circ(400, 22, 4, "#d6dade", INK, 1.6)
    p += shadow(path(rr(70, 58, 500, 340, 20), lin("#7a5232", "#4a2e18"), INK, 3.4), dx=0, dy=6, sd=6)
    p += path(rr(88, 76, 390, 296, 26), "#17181a", INK, 3) + path("M104 96Q283 84 462 96Q474 224 462 352Q283 364 104 352Q92 224 104 96Z", rad("#2f4a58", "#0c151a", r=.75), INK, 2)
    p += "".join(line([(100, y), (466, y)], "#000", 1.4, opacity=.16) for y in range(96, 354, 5)) + path("M112 104Q200 92 300 94Q170 150 116 260Q106 180 112 104Z", "#fff", None, opacity=.07)
    p += path(rr(494, 82, 60, 284, 8), "#2b1c10", INK, 2) + "".join(circ(524, 116 + i * 52, 16, lin("#d6dade", "#7c838a"), INK, 2) + line([(524, 116 + i * 52), (524 + 9 * math.cos(i * 2 - 1), 116 + i * 52 + 9 * math.sin(i * 2 - 1))], INK, 2.6) for i in (0, 1)) + "".join(line([(504, y), (544, y)], "#0f0a06", 3.4) for y in range(206, 350, 11))
    return p + image("bonus-upgrades/vhs.png", 390, 340, 170, 170) + text(120, 128, "PLAY", 24, "lcd14", "#8dff9a") + poly([(212, 104), (212, 128), (232, 116)], "#8dff9a", None)


asset("bonus-shop/vhs.png", 640, 480, tv(), "VHS screen: watch the unlocked cutscenes again", layout={"rows": [{"rect": [116, 146 + i * 39, 330, 32]} for i in range(5)], "row_art": "bonus-shop/vhs-row.png", "back": [30, 430]})
asset("bonus-shop/vhs-row.png", 334, 36, [path(rr(0, 0, 330, 32, 3), *(("#8dff9a", None) if s == "over" else ("#000000", "#3a6a4a")), 1.4, opacity=1 if s == "over" else .5) + (at(20, 18, lock(.72)) if s == "locked" else poly([(13, 8), (13, 24), (27, 16)], "#0c151a" if s == "over" else "#8dff9a", None)) for s in ("idle", "over", "locked")],
      "one recording; frames idle, over, locked", anchor=(2, 2), cols=1, layout={"title": slot(40, 0, 284, 32, "ui", 18, "#8dff9a", "left", "middle"), "title_over_color": "#0c151a"})

# --- map between shop and flight ---------------------------------------------------------------
SPOTS = [(150, 176), (214, 226), (300, 190), (372, 262), (470, 208)]


def map_board():
    p = wood_grain(0, 0, 640, 480, 81, 72, ("#9c6f44", "#7a5231"))
    sheet = [(22, 40), (120, 34), (250, 42), (400, 33), (560, 40), (566, 160), (560, 290), (567, 372), (430, 366), (300, 374), (140, 367), (26, 374), (20, 260), (27, 130)]
    p += shadow(poly(sheet, lin("#f3e3b8", "#dcc48c"), "#7d6333", 1.6), dx=2, dy=5, sd=5)
    d = poly_d(sheet)
    sea = "M330 20C300 90 352 130 336 196C322 250 362 300 340 390H600V20Z"
    p += clip(d, path(sea, "#a9cfd6", "#6f8f8f", 1.6), "".join(path(f"M{x} {y}q5 -5 10 0t10 0", None, "#6f9aa3", 1.5) for x, y in ((372, 80), (430, 120), (510, 90), (400, 330), (500, 320), (540, 260), (420, 170))),
              "".join(line([(x, 30), (x, 380)], "#b79d60", .7, opacity=.5) for x in range(84, 566, 60)) + "".join(line([(18, y), (568, y)], "#b79d60", .7, opacity=.5) for y in range(94, 370, 60)),
              "".join(path(f"M{x - 13} {y}L{x} {y - 22}L{x + 13} {y}M{x - 4} {y - 14}l4 4l4 -5", None, "#8a7440", 1.6) for x, y in ((92, 320), (116, 330), (250, 330), (280, 100), (180, 96), (226, 112))))
    # ramp and route
    p += path("M52 150H76C88 150 86 178 104 180H116L112 192H52Z", "#ffffff", "#5b4a22", 2) + text(56, 142, "HOME", 13, "note", "#5b4a22")
    p += curve([(118, 176), *SPOTS, (536, 176)], RED, 3.2, stroke_dasharray="9 7")
    p += at(536, 170, path("M0 8V-22M0 -22L18 -15L0 -8", "#e8352b", "#5b1410", 2)) + text(498, 194, "FREEDOM!", 14, "note", "#5b1410")
    from draw_hud import mini
    for i, (x, y) in enumerate(SPOTS):
        p += circ(x, y, 24, "#fbf3da", "#5b4a22", 2) + clip(f"M{x - 23} {y}A23 23 0 0 1 {x + 23} {y}A23 23 0 0 1 {x - 23} {y}Z", at(x, y, mini(i), s=.62))
        p += text(x, y + 38, ("Snowman", "Snowmound", "Rocky Hill", "Iceberg", "The Wall")[i], 13, "note", "#3b2f12", "middle")
    p += at(74, 246, circ(0, 0, 25, None, "#8a7440", 1.6) + poly(star(0, 0, 31, 7, 4), "#e3cf98", "#8a7440", 1.6) + poly([(0, -31), (5, -5), (0, 0), (-5, -5)], RED, None) + text(0, -36, "N", 12, "note", "#5b4a22", "middle"))
    return p + pin(34, 50) + pin(554, 50) + pin(36, 364) + pin(556, 362)


asset("map/background.png", 640, 480, map_board(), "`stage`: the map, Story mode", layout={"obstacles": [list(q) for q in SPOTS], "cross": "map/cross.png", "poster": {"art": "map/poster.png", "stage": [488, 252]}, "hint": {"art": "map/hint.png", "stage": [22, 378]},
      "day": {"art": "map/day.png", "stage": [500, 26]}, "fly": [506, 440]})


def classic_map():
    p = wood_grain(0, 0, 640, 480, 81, 72, ("#9c6f44", "#7a5231")) + shadow(rect(20, 36, 546, 336, lin("#2c62a0", "#1b3f70"), "#0e2444", 2, 2), dx=2, dy=5, sd=5)
    p += clip("M20 36H566V372H20Z", *[line([(x, 36), (x, 372)], "#fff", .6, opacity=.2) for x in range(20, 566, 18)], *[line([(20, y), (566, y)], "#fff", .6, opacity=.2) for y in range(36, 372, 18)])
    white = dict(stroke="#eaf4ff", sw=2)
    p += path("M44 150H72C88 150 84 194 106 196L132 184", None, **white) + path("M44 196H132V320", None, "#eaf4ff", 1.2, stroke_dasharray="6 4") + path("M132 184C220 60 330 70 400 150S500 300 540 306", None, "#ffe14a", 2.6, stroke_dasharray="9 6")
    p += line([(30, 320), (556, 320)], "#eaf4ff", 2) + "".join(line([(132 + i * 68, 314), (132 + i * 68, 326)], "#eaf4ff", 1.8) + text(132 + i * 68, 342, f"{i}000" if i else "0", 13, "note", "#eaf4ff", "middle") for i in range(7))
    p += at(540, 306, path("M0 14V-22M0 -22L16 -15L0 -8", "#ff5a48", "#ffffff", 1.6)) + text(538, 272, "6000 ft", 17, "note", "#ffe14a", "middle")
    p += at(262, 86, cast.penguin_side(True, beak="ahead", wing=70), r=66, s=.5) + text(330, 66, "me (artist's impression)", 14, "note", "#eaf4ff") + curve([(326, 64), (318, 68), (312, 76)], "#eaf4ff", 1.4)
    p += text(40, 62, "PLAN C: JUST FLY", 20, "note", "#eaf4ff") + path("M160 130A44 44 0 0 1 176 162", None, "#eaf4ff", 1.4) + text(182, 150, "40°", 13, "note", "#eaf4ff") + text(150, 236, "gravity: annoying", 13, "note", "#eaf4ff", opacity=.85) + text(330, 230, "v² / g = far enough?", 14, "note", "#eaf4ff", opacity=.85)
    return p + pin(32, 46) + pin(554, 46) + pin(32, 362) + pin(554, 362)


asset("map/background-classic.png", 640, 480, classic_map(), "the map in Classic mode", layout={"hint": {"art": "map/hint.png", "stage": [22, 378]}, "day": {"art": "map/day.png", "stage": [500, 26]}, "fly": [506, 440]})
asset("map/cross.png", 62, 62, path("M-22 -20Q0 -2 21 22M20 -22Q2 2 -21 20", None, "#7d0f08", 8, opacity=.9) + path("M-22 -20Q0 -2 21 22M20 -22Q2 2 -21 20", None, "#e8352b", 5), "over a destroyed obstacle", anchor=(31, 31), scale=3)
asset("map/poster.png", 146, 190, paper(0, 0, 130, 172, curl=True) + text(65, 26, "NEXT TARGET", 17, "head", RED, "middle", letter_spacing=.6) + line([(10, 33), (120, 33)], INK, 1.6) + rect(12, 38, 106, 62, lin("#bfe3f7", "#f3f9fc"), "#8b7a55", 1.2) + line([(10, 120), (120, 120)], "#c9b98f", 1) + pin(65, 4), "wanted poster of the next obstacle", anchor=(6, 5),
      layout={"picture": {"art": "map/target.png", "at": [65, 69]}, "name": slot(6, 101, 118, 19, "head", 15, INK, "center", "middle"), "text": slot(9, 122, 112, 46, "ui", 11.5, "#4b4032", "center", "top")})


def target(i):
    from draw_hud import mini
    return clip("M-52 -30H52V30H-52Z", path("M-52 18Q0 12 52 18V31H-52Z", "#fff", "#a9bccb", 1) if i != 3 else "", at(0, 2, mini(i), s=.92 if i else .84))


asset("map/target.png", 106, 62, [target(i) for i in range(5)], "poster picture, frame = obstacle", anchor=(53, 31), scale=3)
asset("map/hint.png", 484, 100, at(0, 0, paper(0, 0, 462, 78, curl=True) + line([(48, 8), (48, 70)], "#e08a80", 1.2) + "".join(line([(8, y), (454, y)], "#a9c4d8", .8) for y in (22, 38, 54, 70)) + "".join(circ(16, y, 4, "#8a6238", INK, .8) for y in (18, 60)) + tape(231, 2, 60, -2)),
      "a tip on a torn page; tilt it by -10 to 10 degrees around its middle", anchor=(8, 12), layout={"text": slot(58, 10, 394, 62, "note", 18, "#2c3a55", "left", "middle"), "pivot": [231, 39]})
asset("map/day.png", 130, 122, sticky(114, 104, "yellow") + pin(57, 4), "the day's note", anchor=(6, 6),
      layout={"day": slot(6, 14, 102, 80, "note", 30, "#3b3222", "center", "middle"), "quote": slot(7, 14, 100, 84, "note", 12.5, "#3b3222", "center", "middle"), "crossed": [slot(10 + 32 * i, 16, 28, 28, "note", 19, "#8b7a4a", "center", "middle") for i in range(3)], "crossed_today": slot(6, 44, 102, 54, "note", 38, RED, "center", "middle"), "cross": "map/day-cross.png"})
asset("map/day-cross.png", 32, 32, path("M-11 -10L11 10M10 -11L-10 11", None, "#c2281f", 2.8, opacity=.9), "crosses out a past day on the note", anchor=(16, 16), scale=4)

# --- results -----------------------------------------------------------------------------------
ROW_Y, ROW_H = 74, 48
FIGURES = {
    "distance": arrow(-13, 0, 6, 0, "#ff7a5a") + head(14, 0, 0, "#ff7a5a"),
    "altitude": arrow(0, 12, 0, -5, "#4aa8f0") + head(0, -13, -90, "#4aa8f0"),
    "duration": at(0, 0, rule_icon("duration"), s=.85), "speed": at(0, 1, rule_icon("speed"), s=.85),
    "destruction": poly(star(0, 0, 15, 7, 9, jitter=.12, seed=3), "#ff8a1c", INK, 1.6) + poly(star(0, 0, 8, 4, 9, seed=5), "#ffe14a", None),
}


def results_board(rows, tint):
    h = ROW_Y + ROW_H * rows + 66
    p = shadow(path(rr(0, 0, 520, h, 10), lin("#a87848", "#6c4727"), INK, 3), dx=0, dy=5, sd=6) + paper(14, 20, 492, h - 34, curl=False)
    p += path(rr(190, -14, 140, 30, 6), lin("#d6dade", "#868d95"), INK, 2.4) + path(rr(206, -4, 108, 9, 4), "#5b6067", INK, 1.4) + circ(260, -14, 9, "#aab1b8", INK, 2.4) + circ(260, -14, 3.4, "#5b6067", None)
    p += rect(14, 60, 492, 4, tint, None)
    for i, (k, icon) in enumerate(list(FIGURES.items())[:rows]):
        y = ROW_Y + ROW_H * i
        p += path(rr(24, y, 472, ROW_H - 6, 5), "#000", None, opacity=.045 if i % 2 else .09) + at(46, y + 21, icon) + text(70, y + 18, k.upper(), 14, "head", INK)
        p += path(rr(70, y + 24, 250, 11, 4), "#4a4034", INK, 1.4)
    y = ROW_Y + ROW_H * rows
    return p + line([(24, y + 4), (496, y + 4)], INK, 1.8) + line([(24, y + 7), (496, y + 7)], INK, .8) + text(330, y + 32, "TOTAL", 18, "head", INK, "end"), h


for name, rows, tint, stage, use in (("story", 5, "#d8342a", 46, "Story"), ("classic", 4, "#3fae2e", 70, "Classic"), ("arcade", 4, "#8a3fd0", 70, "Arcade")):
    art, h = results_board(rows, tint)
    y = ROW_Y + ROW_H * rows
    unit = {"story": "ft ft s mph %", "classic": "ft ft s mph", "arcade": "ft ft s mph"}[name].split()
    asset(f"results/{name}.png", 540, h + 42, art, f"results after a flight, {use} mode; over the darkened flight", anchor=(10, 28),
          layout={"stage": [60, stage], "title": slot(24, 26, 472, 32, "head", 25, INK, "center", "middle"),
                  "rows": [{"value": slot(180, ROW_Y + ROW_H * i + 2, 140, 20, "ui", 17, INK, "right", "middle"), "meter": [71.4, ROW_Y + ROW_H * i + 25.4, 247, 8.2], "cash": slot(336, ROW_Y + ROW_H * i, 152, 42, "head", 20, GREEN if name != "arcade" else "#6a2fb0", "right", "middle"), "record": [334, ROW_Y + ROW_H * i + 28]} for i in range(rows)],
                  "units": unit, "meter_art": "results/meter.png", "total": slot(336, y + 10, 152, 32, "head", 24, GREEN if name != "arcade" else "#6a2fb0", "right", "middle"), "continue": slot(24, y + 12, 200, 28, "ui", 13, "#8b7a55", "left", "middle")})
asset("results/meter.png", 247, 8.2, rect(0, 0, 247, 8.2, lin("#4aa8f0", "#5fd36a", "#ffd23c", "#ff8a1c", a=0), None, r=3) + rect(1, 1, 245, 2.6, "#fff", None, r=1.3, opacity=.45), "meter against the record, cropped from the right (1-400)", scale=2)
asset("results/record.png", 100, 40, at(0, 0, rect(-40, -10, 80, 20, "#fff", None, r=3, opacity=.75) + rect(-40, -10, 80, 20, None, RED, 2.4, 3) + text(0, 5.4, "NEW RECORD", 13.5, "head", RED, "middle", letter_spacing=.4), r=-7),
      "`results_score_record` stamp; drop it in from 200% size", anchor=(50, 20), scale=4)


def achievements():
    p = shadow(path(rr(0, 0, 420, 330, 10), lin("#a87848", "#6c4727"), INK, 3), dx=0, dy=5, sd=6) + paper(14, 20, 392, 296, curl=False) + rect(14, 60, 392, 4, "#d39a17", None)
    p += text(210, 50, "CHALLENGES COMPLETED", 24, "head", INK, "middle") + poly(star(44, 41, 13, 6, 5), "#ffc82e", INK, 1.8) + poly(star(376, 41, 13, 6, 5), "#ffc82e", INK, 1.8)
    p += "".join(line([(28, 98 + i * 30), (392, 98 + i * 30)], "#c9b98f", 1) for i in range(6))
    return p + line([(28, 270), (392, 270)], INK, 1.8) + text(270, 298, "TOTAL", 17, "head", INK, "end")


asset("results/challenges.png", 440, 350, achievements(), "`resultsAchievements`: second page after a day with new challenges; up to six rows, then scroll", anchor=(10, 10),
      layout={"stage": [110, 74], "rows": {"at": [28, 70], "step": 30, "count": 6, "name": slot(6, 0, 250, 28, "ui", 17, INK, "left", "middle"), "reward": slot(256, 0, 102, 28, "head", 16, GREEN, "right", "middle")}, "total": slot(276, 276, 112, 30, "head", 21, GREEN, "right", "middle")})
asset("results/bonus-points.png", 340, 220, shadow(path(rr(0, 0, 320, 196, 12), lin("#6a4fd0", "#2c1c7a"), INK, 3), dx=0, dy=5, sd=6) + path(rr(8, 8, 304, 180, 8), None, "#ff5a8a", 2) + text(160, 44, "BONUS POINTS EARNED", 22, "head", "#fff", "middle", stroke=INK, sw=4)
      + circ(72, 114, 38, lin("#ffe88a", "#d39a17"), INK, 3) + circ(72, 114, 30, None, "#8a5c0a", 1.6) + text(72, 126, "BP", 32, "head", "#6b4504", "middle"), "`results_arcade_BP`: last page in Arcade mode", anchor=(10, 10),
      layout={"stage": [160, 140], "points": slot(122, 78, 180, 70, "head", 46, "#ffe14a", "center", "middle"), "continue": slot(20, 158, 280, 24, "ui", 13, "#cfc4ff", "center", "middle")})

# --- end of a game -----------------------------------------------------------------------------


def ending(mode):
    story = mode == "story"
    p = rect(0, 0, 640, 480, lin((0, "#ff9a5a"), (.4, "#ffd39a"), (.68, "#fff1d6"), (1, "#ffffff")) if story else lin((0, "#3f8fe0"), (.6, "#bfe3f7"), (1, "#ffffff")), None)
    p += g("".join(poly([(320, 330), (320 + 700 * math.cos(math.radians(a)), 330 + 700 * math.sin(math.radians(a))), (320 + 700 * math.cos(math.radians(a + 7)), 330 + 700 * math.sin(math.radians(a + 7)))], "#fff", None) for a in range(180, 361, 14)), opacity=.2)
    p += g(peak(70, 372, 120, 90, 3), peak(580, 372, 130, 110, 8), opacity=.8) + snowfield(366, 17, "#dbe5ee", 8)
    p += blur(4, oval(102, 452, 78, 9, "#3d5a70", None, opacity=.35)) + at(102, 448, big_penguin("calm", (1.5, -1), "hips" if story else "up", "open"), s=.86)
    return p + "".join(rect(r_.uniform(0, 640), r_.uniform(0, 300), 5, 9, r_.choice(("#ee1410", "#14cc0a", "#08cfe8", "#ffc82e", "#ffffff")), None, transform=f"rotate({r_.randint(-40, 40)} 320 150)") for r_ in [rng(9 if story else 4)] for _ in range(60))


def ending_board():
    p = board(0, 0, 400, 404, seed=91, plank=50) + snowcap(6, 392, 1, 11, 3) + paper(18, 56, 364, 296, curl=False)
    for i, s in enumerate(("DAYS", "CHALLENGES", "TOTAL")):
        y = 126 + i * 34
        p += text(36, y + 21, s, 17, "head", INK if i < 2 else RED) + line([(34, y + 30), (366, y + 30)], "#c9b98f" if i != 1 else INK, 1 if i != 1 else 1.8)
    return p


for mode in ("story", "classic"):
    asset(f"ending/{mode}.png", 640, 480, ending(mode), f"after winning {mode.capitalize()} mode")
asset("ending/board.png", 416, 426, ending_board(), "`endgame_body`: how the game went", anchor=(8, 14),
      layout={"stage": [222, 38], "title": slot(18, 10, 364, 42, "head", 28, "#ffffff", "center", "middle"), "days": slot(30, 62, 340, 28, "head", 21, INK, "center", "middle"), "points_heading": slot(230, 98, 138, 24, "ui", 14, "#8b7a55", "right", "middle"),
              "rows": [slot(230, 128 + i * 34, 138, 26, "head", 19, "#1f5fae" if i < 2 else RED, "right", "middle") for i in range(3)], "comment": slot(32, 236, 336, 56, "note", 18, "#2c3a55", "center", "top"), "unlocked": slot(32, 300, 336, 44, "ui", 16, GREEN, "center", "middle"), "done": [150, 360]})
asset("ending/unlocked.png", 220, 90, at(0, 0, rect(-98, -31, 196, 62, "#ffffff", None, r=6, opacity=.85) + rect(-98, -31, 196, 62, None, "#2f9e2f", 3.4, 6) + text(0, -2, "UNLOCKED", 27, "head", "#2f9e2f", "middle", letter_spacing=2) + text(0, 20, "Classic and Arcade mode", 15, "ui", "#2f9e2f", "middle"), r=-6), "stamp when Story mode is won for the first time", anchor=(110, 45), scale=3)
