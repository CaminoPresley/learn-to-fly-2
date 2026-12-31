"""The workshop, the catalogs and the arcade budget."""
import cast
from artkit import *
from uikit import *

# --- workshop ----------------------------------------------------------------------------------


def workshop():
    p = wood_grain(0, 0, 640, 480, 11, 80, ("#a8794c", "#8f6440"), vertical=True)
    p += rect(0, 0, 640, 480, rad(("0", "#ffe9b8", .34), ("1", "#2a1608", .5), at=(.45, .2), r=.85), None)
    # window with a view of the ramp
    p += rect(380, 34, 98, 0, None, None)
    # shelf and tools behind the panels
    p += rect(0, 372, 640, 108, lin("#7a5434", "#4a2f1b"), None) + rect(0, 366, 640, 12, lin("#c2925f", "#8a5f39"), INK, 2) + "".join(
        line([(x, 380), (x, 480)], "#3a2413", 1.4) for x in range(60, 640, 80))
    p += at(520, 330, path("M-14 36L-10 -44H10L14 36Z", lin("#c9ccd1", "#7b8087", a=0), INK, 2) + poly([(-16, -44), (16, -44), (22, -64), (-22, -64)], lin("#8d9298", "#5a5f66"), INK, 2), s=.9)
    p += at(596, 362, path("M-22 0V-34H22V0Z", lin("#d9453a", "#8f1d14"), INK, 2.2) + path("M-10 -34V-42H10V-34", None, INK, 3) + rect(-22, -24, 44, 5, "#7a160e", None) + rect(-5, -26, 10, 9, "#f0d060", INK, 1.2))
    for x, y, r in ((502, 60, 14), (536, 52, -8), (572, 62, 5)):
        p += at(x, y, circ(0, 0, 3, "#2b2b2b", None) + (path("M-4 4H4V52Q0 58 -4 52Z", lin("#c9ccd1", "#83888f", a=0), INK, 1.6) + path("M-10 52A10 10 0 1 0 10 52L6 56A6 6 0 0 1 -6 56Z", "#aeb3b9", INK, 1.6) if r > 0 else
                                                      rect(-3, 2, 6, 40, "#c08a50", INK, 1.6, 2) + rect(-15, 40, 30, 14, lin("#9ba1a8", "#5b6067"), INK, 1.8, 2)), r=r)
    p += at(130, 20, "".join(line([(x, -20), (x, 30)], INK, 1) for x in ()))
    # hanging lamp glow
    return p + blur(26, oval(240, 30, 230, 60, "#fff2c4", None, opacity=.3))


asset("shop/background.png", 640, 480, workshop(), "workshop behind the shop, catalog and save window")


def hanging(w, h, body, seed=3):
    return line([(22, -14), (22, 4)], INK, 2.6) + line([(w - 22, -14), (w - 22, 4)], INK, 2.6) + board(0, 0, w, h, seed, 7, plank=24) + body


asset("shop/cash.png", 214, 64, hanging(200, 42, rect(8, 7, 184, 28, lin("#16231a", "#050a06"), INK, 1.8, 4) + text(18, 28, "CASH", 15, "head", "#6fae76")), "cash display", anchor=(7, 14),
      layout={"stage": [14, 14], "text": slot(62, 7, 122, 28, "head", 20, "#8dff9a", "right", "middle")})
asset("shop/day.png", 114, 64, hanging(100, 42, paper(8, 7, 84, 28, curl=False), 5), "day display", anchor=(7, 14), layout={"stage": [224, 14], "text": slot(8, 7, 84, 28, "head", 17, INK, "center", "middle")})

# upgrades
ICONS = {
    "length": path("M-15 -9H-5C2 -9 2 9 9 9H16V13H-15Z", lin("#ffffff", "#bcdcea"), INK, 1.8) + path("M-9 -14H9M9 -14l-5 -3M9 -14l-5 3", None, "#d8342a", 2.2),
    "height": path("M-14 13V-3Q-4 -2 0 6T14 8V13Z", lin("#ffffff", "#bcdcea"), INK, 1.8) + path("M8 2V-15M8 -15l-4 5M8 -15l4 5", None, "#d8342a", 2.2),
    "fuel": path("M-10 13V-9L-5 -14H10V13Z", lin("#ff6a5a", "#b81f14"), INK, 1.8) + path("M-4 -10H6", None, INK, 2.2) + path("M0 -4C5 1 6 4 6 6A6 6 0 0 1 -6 6C-6 4 -4 1 0 -4Z", "#ffd24a", INK, 1.4),
}
CELL_X, CELL_W = 118, 22


def upgrades():
    p = board(0, 0, 350, 152, seed=8, plank=50)
    for i, (k, label) in enumerate((("length", "LENGTH"), ("height", "HEIGHT"), ("fuel", "FUEL"))):
        y = 26 + i * 50
        p += path(rr(8, y - 19, 334, 38, 6), lin("#fff8e6", "#e6d7b2"), INK, 1.8)
        p += at(30, y, ICONS[k], s=.95) + text(52, y + 6, label, 16, "head", INK)
        p += path(rr(CELL_X - 4, y - 13, CELL_W * 10 + 6, 26, 5), "#3b3227", INK, 1.6)
    return p


asset("shop/upgrades.png", 364, 168, upgrades(), "the three upgrade bars", anchor=(6, 5),
      layout={"stage": [14, 72], "rows": [[8, 7 + i * 50, 334, 38] for i in range(3)], "cells": [[CELL_X, 26 + i * 50] for i in range(3)], "cell_step": CELL_W, "cell_count": 10})


def cell(kind):
    if kind == "empty":
        return rect(0, -10, 19, 20, "#5a4e3f", "#241d15", 1.2, 2.5)
    a, b = {"owned": ("#ffe07a", "#e69a12"), "reach": ("#b9f090", "#4bb02c"), "too-dear": ("#ff9384", "#c22a1c"), "target": ("#ffffff", "#9ff06a")}[kind]
    return rect(0, -10, 19, 20, lin(a, b), "#241d15", 1.2, 2.5) + rect(2, -8.4, 15, 6, "#fff", None, r=1.5, opacity=.45)


KINDS = ("empty", "owned", "reach", "target", "too-dear")
asset("shop/upgrade-cell.png", 23, 24, [cell(k) for k in KINDS], "one level of an upgrade bar: owned; affordable up to the mouse; the level under the mouse; beyond the player's cash", anchor=(2, 12), scale=4, layout={"states": list(KINDS)})


def gear_box(label, state):
    fill = {"idle": ("#f7ecd0", "#d6c190"), "over": ("#ffffff", "#ffe08a"), "down": ("#d9c79c", "#efe0b8")}[state]
    p = shadow(path(rr(0, 0, 112, 122, 8), lin("#a87848", "#6c4727"), INK, 2.6), dx=0, dy=3, sd=2) + path(rr(7, 7, 98, 86, 5), lin(*fill), INK, 1.8)
    p += clip(rr(7, 7, 98, 86, 5), path("M7 7H105V26Q56 40 7 26Z", "#fff", None, opacity=.35))
    p += path(rr(7, 97, 98, 19, 4), "#2f2116", INK, 1.4) + text(56, 112, label, 13, "head", "#ffe9b8", "middle", letter_spacing=.6)
    return p


for i, label in enumerate(("SLEIGH", "GLIDER", "BOOST", "PAYLOAD")):
    asset(f"shop/box-{label.lower()}.png", 122, 132, [gear_box(label, s) for s in STATES[:3]], "equipment box, opens the catalog; frames idle, over, down", anchor=(5, 4),
          layout={"stage": [14 + i * 118, 234], "icon": [12, 6, 88, 88], "empty": slot(7, 7, 98, 86, "hand", 17, "#8b7a55", "center", "middle")})

asset("shop/hint.png", 486, 102, shadow(path(rr(0, 0, 472, 88, 7), lin("#fffdf4", "#ece0c0"), INK, 2.4), dx=0, dy=2, sd=2) + line([(12, 27), (460, 27)], "#c9b98f", 1.3) + tape(14, 4, 40, -36) + tape(458, 4, 40, 36),
      "`shop_hint`: what the mouse is over", anchor=(7, 7), layout={"stage": [14, 382], "title": slot(30, 5, 280, 21, "head", 16, INK, "left", "middle"), "price": slot(310, 5, 134, 21, "head", 16, "#2d7a22", "right", "middle"), "text": slot(14, 32, 444, 52, "ui", 15, "#4b4032")})
for i, c in enumerate(STICKY):
    asset(f"shop/note-{c}.png", 122, 112, sticky(108, 96, c) + tape(54, 0, 34, -3), "sticky note", anchor=(6, 8), layout={"stage": [[372, 16], [376, 126]][i % 2], "text": slot(8, 12, 92, 78, "note", 13, "#3b3222", "center", "middle")})

P_BTN = [("ready", "READY!", 60, "red", 25), ("challenges", "CHALLENGES", 36, "blue", 17), ("medals", "MEDALS", 36, "yellow", 17), ("bonus-shop", "BONUS SHOP", 36, "green", 17), ("save", "SAVE", 36, "grey", 17)]
ys, y = [], 14
for _, _, h, _, _ in P_BTN:
    ys.append(y)
    y += h + 14


def right_panel():
    return board(0, 0, 190, y + 4, seed=12, plank=46) + path(rr(-22, 60, 26, 70, 7), lin("#a87848", "#6c4727"), INK, 2.6) + path("M-14 84l8 11l-8 11", None, "#ffe9b8", 3)


asset("shop/right-panel.png", 224, y + 16, right_panel(), "`shop_right`: slides out from the right edge, the tab stays visible", anchor=(28, 5),
      layout={"stage_open": [494, 40], "stage_closed": [622, 40], "buttons": {n_: [10, yy] for (n_, *_), yy in zip(P_BTN, ys)} | {"new-budget": [10, ys[1]]}})
for name, label, h, color, size in P_BTN + [("new-budget", "NEW BUDGET", 36, "yellow", 17)]:
    button(f"shop/{name}.png", 126, h, color, "in the right panel", label, size=size)

# --- catalog -----------------------------------------------------------------------------------
PW, PH = 304, 424


def page(side, omega_):
    left = side == "left"
    a, b, edge = ("#fffef8", "#e9dfc6", "#8b8066") if not omega_ else ("#3a3a3e", "#0f0f11", "#000000")
    d = f"M{PW} 8Q{PW * .6:.0f} -6 6 4V{PH - 6}Q{PW * .6:.0f} {PH - 12} {PW} {PH}Z"
    p = path(d, lin(a, b, a=0), INK, 2.4)
    p += clip(d, rect(PW - 46, -10, 46, PH + 20, lin(("0", "#000", 0), ("1", "#000", .34), a=0), None), path(f"M6 4Q{PW * .6:.0f} -6 {PW} 8V44H6Z", "#d8342a" if not omega_ else "#0a0a0b", None),
              path(f"M6 44H{PW}V47H6Z", "#7d130b" if not omega_ else "#f2b51d", None), rect(PW - 46, -10, 46, 58, lin(("0", "#000", 0), ("1", "#000", .3), a=0), None))
    if omega_:
        p += clip(d, at(PW / 2, 330, omega(0, 0, 330, fill="#2a2a2d")))
    stack = "".join(path(f"M{6 - i * 2} {6 + i * 2}V{PH - 6 + i * 2}Q{PW * .6:.0f} {PH - 12 + i * 2} {PW} {PH + i * 2}", None, edge, 1.2) for i in (1, 2, 3))
    p = stack + p
    return p if left else at(PW, 0, p, sx=-1)


for om in (False, True):
    for side in ("left", "right"):
        pre = "omega-" if om else ""
        ink = "#ffce2e" if om else "#ffffff"
        x0 = 20 if side == "left" else 16
        asset(f"catalog/{pre}{side}.png", PW + 12, PH + 18, page(side, om), f"{'Omega Catalog' if om else 'catalog'}, {side} page", anchor=(8 if side == "left" else 4, 6),
              layout={"stage": [16 if side == "left" else 16 + PW, 24], "title": slot(x0, 9, 268 if side == "left" else 236, 32, "head", 21, ink, "left" if side == "left" else "right", "middle"), "cards": [[x0, 53], [x0, 227]],
                      "number": slot(x0, PH - 26, 268, 14, "ui", 11, "#8b8066", "center", "middle")})
CW, CH = 268, 168


def card(state, om):
    fill = {"idle": ("#ffffff", "#f1e9d3"), "over": ("#ffffff", "#ffe59a"), "equipped": ("#ffffff", "#cdeeb4")}[state] if not om else {"idle": ("#48484d", "#1b1b1e"), "over": ("#6b5a24", "#2a220a"), "equipped": ("#3d5a33", "#16240f")}[state]
    ink = "#ffce2e" if om else INK
    p = path(rr(0, 0, CW, CH, 7), lin(*fill), INK if not om else "#f2b51d", 2)
    p += path(rr(8, 30, 112, 104, 5), rad(*(("#ffffff", "#dbe9f0") if not om else ("#5d5d62", "#141416")), r=.7), "#a9b7c0" if not om else "#6a5210", 1.3)
    p += line([(8, 26), (CW - 8, 26)], "#cdbf9b" if not om else "#6a5210", 1.2)
    for yy in (62, 100):
        p += path(rr(130, yy, 130, 13, 4), "#4a4034" if not om else "#000", INK, 1.5)
        p += "".join(line([(130 + 130 * i / 4, yy + 9), (130 + 130 * i / 4, yy + 12)], "#8b7d66", 1) for i in (1, 2, 3))
    return p


for om in (False, True):
    ink, soft = ("#ffce2e", "#d8c48a") if om else (INK, "#6b5f49")
    asset(f"catalog/{'omega-' if om else ''}card.png", CW + 6, CH + 6, [card(s, om) for s in ("idle", "over", "equipped")], "one item; frames idle, over, equipped", anchor=(3, 3),
          layout={"icon": [12, 30, 104, 104], "name": slot(10, 3, 200, 22, "head", 15.5, ink, "left", "middle"), "family": slot(130, 30, 130, 16, "ui", 12, soft, "left", "middle"),
                  "gauges": [{"rect": [131.5, 63.5, 127, 10], "label": slot(130, 47, 130, 14, "ui", 12, ink, "left", "middle")}, {"rect": [131.5, 101.5, 127, 10], "label": slot(130, 85, 130, 14, "ui", 12, ink, "left", "middle")}],
                  "gauge_fill": "catalog/gauge.png", "price": slot(130, 122, 130, 36, "head", 21, "#2d7a22" if not om else "#8dff9a", "right", "middle"), "stamp": [64, 140], "uses": {"at": [138, 70], "step": 15, "art": "catalog/shot.png"}})
asset("catalog/gauge.png", 127, 10, rect(0, 0, 127, 10, lin("#ff5a3a", "#ffd23c", "#4fc93a", a=0), None, r=3) + rect(1, 1.4, 125, 3, "#fff", None, r=1.5, opacity=.4), "gauge fill, cropped from the right (1-400)", scale=3)
asset("catalog/shot.png", 14, 14, [path("M-5 -4H3Q6 0 3 4H-5Z", lin("#ff8a5a", "#d3321f"), INK, 1.3), circ(0, 0, 4.4, None, INK, 3.4) + circ(0, 0, 4.4, None, "#4fc93a", 1.6)], "`Gauge::Uses`: frame 0 once per shot; frame 1 for a boost that is held",
      anchor=(7, 7), scale=5)


def badge(s, color, r, w=92):
    return at(0, 0, rect(-w / 2, -11, w, 22, "#ffffff", None, r=4, opacity=.72) + rect(-w / 2, -11, w, 22, None, color, 2.6, 4) + rect(-w / 2 + 3.4, -7.6, w - 6.8, 15.2, None, color, 1, 2) + text(0, 5.6, s, 15, "head", color, "middle", letter_spacing=.8), r=r)


asset("catalog/stamp-owned.png", 104, 44, badge("OWNED", "#2a6fb5", -8, 76), "stamp", anchor=(52, 22), scale=3)
asset("catalog/stamp-equipped.png", 114, 46, badge("EQUIPPED", "#2f9e2f", -8), "stamp", anchor=(57, 23), scale=3)
asset("catalog/stamp-too-expensive.png", 134, 48, badge("CAN'T AFFORD", "#c2281f", -8, 116), "stamp", anchor=(67, 24), scale=3)


def corner(state, om):
    q = 46 if state == "over" else 34 if state == "idle" else 40
    a, b = ("#ffffff", "#cbbf9f") if not om else ("#77777c", "#1c1c1f")
    p = poly([(0, 0), (-q, 0), (0, -q)], "#000", None, opacity=.28)
    return p + path(f"M0 {-q}Q{-q * .36:.1f} {-q * .8:.1f} {-q} 0Q{-q * .62:.1f} {-q * .56:.1f} {-q * .7:.1f} {-q * .72:.1f}Q{-q * .4:.1f} {-q * .62:.1f} 0 {-q}Z", lin(a, b, a=45), INK, 1.8) \
        + path(f"M{-q * .36:.1f} {-q * .12:.1f}h{q * .24:.1f}m-6 -5l6 5l-6 5", None, "#c2281f" if not om else "#f2b51d", 2.8)


for om in (False, True):
    pre = "omega-" if om else ""
    asset(f"catalog/{pre}next.png", 66, 66, [corner(s, om) for s in STATES[:3]], "turned corner, next page; frames idle, over, down", anchor=(63, 63), layout={"stage": [16 + 2 * PW - 6, 24 + PH - 6]}, scale=3)
    asset(f"catalog/{pre}previous.png", 66, 66, [at(0, 0, corner(s, om), sx=-1) for s in STATES[:3]], "turned corner, previous page; frames idle, over, down", anchor=(3, 63), layout={"stage": [22, 24 + PH - 6]}, scale=3)


def cross(state):
    f = {"idle": ("#ff8a7a", "#c22a1c"), "over": ("#ffc0b5", "#ff5a48"), "down": ("#a82014", "#d8402f")}[state]
    return circ(0, 0, 14, lin(*f), INK, 2.4) + line([(-5, -5), (5, 5)], "#fff", 3.6) + line([(5, -5), (-5, 5)], "#fff", 3.6)


asset("ui/close.png", 36, 36, [cross(s) for s in STATES[:3]], "closes the catalog and boards; frames idle, over, down", anchor=(18, 18), scale=3, layout={"catalog_stage": [612, 40]})


def flip(t, om):
    """The right page on its way over the spine; t runs from 0 (flat right) to 1 (flat left)."""
    a = math.pi * t
    x = PW * math.cos(a)
    lift = 46 * math.sin(a)
    front = t < .5
    tone = (("#fffef8", "#d9cdaf") if not om else ("#4a4a4e", "#101012")) if front else (("#f7efdc", "#c9bb98") if not om else ("#2f2f33", "#0a0a0b"))
    bow = 26 * math.sin(a) * (1 if front else -1)
    d = f"M0 8Q{x * .5 + bow:.1f} {-lift * .55 - 4:.1f} {x:.1f} {4 - lift:.1f}V{PH - 6 - lift * .7:.1f}Q{x * .5 + bow:.1f} {PH - 12 - lift * .3:.1f} 0 {PH}Z"
    head = f"M0 8Q{x * .5 + bow:.1f} {-lift * .55 - 4:.1f} {x:.1f} {4 - lift:.1f}V{44 - lift:.1f}Q{x * .5 + bow:.1f} {36 - lift * .55:.1f} 0 47Z"
    p = path(f"M0 8L{x * 1.12:.1f} {20 - lift * .2:.1f}V{PH:.1f}L0 {PH}Z", "#000", None, opacity=.2)
    p += path(d, lin(*tone, a=0 if front else 180), INK, 2.2) + path(head, "#d8342a" if not om else "#0a0a0b", None, opacity=.95)
    return p + path(d, None, INK, 2.2)


for om in (False, True):
    asset(f"catalog/{'omega-' if om else ''}flip.png", 640, PH + 70, [flip(t, om) for t in (.1, .26, .42, .58, .74, .9)], "turning page, over both pages: play forwards for next, backwards for previous", anchor=(320, 58), cols=2, scale=1, layout={"stage": [320, 24]})

# --- arcade budget -----------------------------------------------------------------------------


def budget_note():
    p = paper(0, 0, 420, 330, r=0, curl=True) + tape(40, 4, 60, -24) + tape(380, 4, 60, 22)
    p += text(210, 46, "ARCADE BUDGET", 28, "head", INK, "middle") + curve([(98, 56), (200, 59), (322, 55)], "#c2281f", 2.4)
    return p + text(210, 80, "One day. One flight. How much can you spend?", 17, "note", "#4b4032", "middle") + text(70, 116, "BUDGET", 14, "head", "#8b7a55", "middle") + text(300, 116, "BEST SCORE", 14, "head", "#8b7a55", "middle")


asset("shop/budget.png", 436, 356, budget_note(), "choice of the arcade budget", anchor=(8, 20),
      layout={"stage": [110, 70], "buttons": [[20, 126 + i * 50] for i in range(3)], "scores": [slot(200, 126 + i * 50, 200, 40, "head", 21, INK, "center", "middle") for i in range(3)], "back": [160, 282]})
for i, (s, color) in enumerate((("1,000 $", "green"), ("5,000 $", "blue"), ("25,000 $", "red"))):
    button(f"shop/budget-{i + 1}.png", 150, 40, color, "arcade budget", s)
